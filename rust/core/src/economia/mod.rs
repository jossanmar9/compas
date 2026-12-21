// Economia: tarifes, domiciliacions (mandats SEPA), rebuts, remeses i el fitxer XML per al banc, com src/pages/economia.php i src/sepa.php.
// Compàs fa rebuts, no factures: els rebuts no entren en el sistema de facturació (Verifactu).
// SPDX-License-Identifier: AGPL-3.0-or-later
// Està partida en trossos: entitats, rebuts, remeses, documents i resum (economia/*.rs).
use crate::entitats::{camp, estat, obs, Defecte, Entitat, Tipus, NOM_PERSONA_SQL};
use crate::escola::{es_major_edat, Opcio};
use crate::{avui, data_valida, db, Compas, Error, Result};
use chrono::{Datelike, Months, NaiveDate};
use rusqlite::{params, params_from_iter, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/* ---------------- IBAN, BIC i identificador de creditor ---------------- */

pub const FORMATS_SEPA: [&str; 2] = ["pain.008.001.02", "pain.008.001.08"];

/// «es12 3456…» → «ES123456…»
pub fn iban_net(iban: &str) -> String {
    iban.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_uppercase()
}

/// Resta mòdul 97 d'un text numèric llarg
pub(super) fn mod97(numeric: &str) -> u32 {
    numeric.bytes().fold(0u32, |r, b| (r * 10 + (b - b'0') as u32) % 97)
}

/// A=10 … Z=35
pub(super) fn lletres_a_numeros(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_uppercase() {
                (c as u32 - 55).to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}

pub fn iban_valid(iban: &str) -> bool {
    let i = iban_net(iban);
    let b = i.as_bytes();
    if i.len() < 15 || i.len() > 34 || !b[..2].iter().all(u8::is_ascii_uppercase) || !b[2..4].iter().all(u8::is_ascii_digit) {
        return false;
    }
    if i.starts_with("ES") && i.len() != 24 {
        return false;
    }
    mod97(&lletres_a_numeros(&format!("{}{}", &i[4..], &i[..4]))) == 1
}

/// Accepta també el compte espanyol antic (CCC de 20 xifres) i el converteix en IBAN
pub fn iban_entrada(s: &str) -> String {
    let i = iban_net(s);
    if i.len() == 20 && i.bytes().all(|b| b.is_ascii_digit()) {
        return format!("ES{:02}{i}", 98 - mod97(&format!("{i}142800")));
    }
    i
}

/// «ES12 3456 7890 …»
pub fn iban_format(iban: &str) -> String {
    iban_net(iban)
        .as_bytes()
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

/// «ES12 •••• 1234»: per als llistats
pub fn iban_amagat(iban: &str) -> String {
    let i = iban_net(iban);
    if i.len() < 8 {
        i
    } else {
        format!("{} •••• {}", &i[..4], &i[i.len() - 4..])
    }
}

pub fn bic_valid(bic: &str) -> bool {
    let b = bic.trim().to_uppercase();
    let b = b.as_bytes();
    (b.len() == 8 || b.len() == 11) && b[..6].iter().all(u8::is_ascii_uppercase) && b[6..].iter().all(u8::is_ascii_alphanumeric)
}

/// Identificador de creditor SEPA (AT-02): país + dígits de control + sufix + NIF
pub fn identificador_creditor(nif: &str, sufix: &str) -> String {
    let nif = iban_net(nif);
    let mut sufix: String = iban_net(sufix).chars().take(3).collect();
    if sufix.is_empty() {
        sufix = "000".into();
    }
    let control = 98 - mod97(&lletres_a_numeros(&format!("{nif}ES00")));
    format!("ES{control:02}{sufix:0>3}{nif}")
}

/// Text amb només els caràcters permesos en SEPA (sense accents, ñ → n, ç → c)
pub fn text_sepa(s: &str, max: usize) -> String {
    let mut o = String::new();
    for c in s.chars() {
        let r: &str = match c {
            'à' | 'á' | 'â' | 'ä' => "a",
            'À' | 'Á' | 'Â' | 'Ä' => "A",
            'è' | 'é' | 'ê' | 'ë' => "e",
            'È' | 'É' | 'Ê' | 'Ë' => "E",
            'ì' | 'í' | 'î' | 'ï' => "i",
            'Ì' | 'Í' | 'Î' | 'Ï' => "I",
            'ò' | 'ó' | 'ô' | 'ö' => "o",
            'Ò' | 'Ó' | 'Ô' | 'Ö' => "O",
            'ù' | 'ú' | 'û' | 'ü' => "u",
            'Ù' | 'Ú' | 'Û' | 'Ü' => "U",
            'ñ' => "n",
            'Ñ' => "N",
            'ç' => "c",
            'Ç' => "C",
            '·' => ".",
            'ª' => "a",
            'º' => "o",
            '’' | '‘' => "'",
            '“' | '”' | '«' | '»' => "",
            '–' | '—' => "-",
            '€' => "EUR",
            '&' => "+",
            c if c.is_ascii_alphanumeric() || "/-?:().,'+ ".contains(c) => {
                o.push(c);
                continue;
            }
            _ => " ",
        };
        o.push_str(r);
    }
    o.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

/// Identificador d'una transacció o missatge: sense espais i amb els caràcters bàsics
pub fn id_sepa(s: &str, max: usize) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '/')
        .take(max)
        .collect()
}

/// «1.234,50 €»
pub fn euros(x: f64) -> String {
    let x = round2(x);
    let neg = x < 0.0;
    let cents = (x.abs() * 100.0).round() as i64;
    let (e, c) = (cents / 100, cents % 100);
    let digits = e.to_string();
    let mut grups = vec![];
    let mut i = digits.len();
    while i > 3 {
        grups.push(&digits[i - 3..i]);
        i -= 3;
    }
    grups.push(&digits[..i]);
    grups.reverse();
    format!("{}{},{c:02} €", if neg { "-" } else { "" }, grups.join("."))
}

/// Arrodoneix a cèntims com round() de PHP (que corregeix l'error de coma flotant: 2,675 → 2,68)
pub fn round2(x: f64) -> f64 {
    ((x * 100.0 * 1e6).round() / 1e6).round() / 100.0
}

pub(super) fn fmt_pct(x: f64) -> String {
    let s = format!("{x:.2}").replace('.', ",");
    format!("{} %", s.trim_end_matches('0').trim_end_matches(','))
}

/// Referència única d'un mandat: «CMP-000012»
pub fn referencia_mandat(id: i64) -> String {
    format!("CMP-{id:06}")
}

mod documents;
mod entitats;
mod rebuts;
mod remeses;
mod resum;
pub use documents::*;
pub use entitats::*;
pub use rebuts::*;
pub use remeses::*;
pub use resum::*;

#[cfg(test)]
mod proves;
