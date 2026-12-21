// Lectura de fulls de càlcul per a la importació: CSV, Excel (.xlsx) i LibreOffice (.ods), com fulls.php.
// L'.xlsx i l'.ods són zips amb XML: es llig el directori central a mà i es descomprimeix amb deflate.
// Copyright (C) 2026 José Vicente Sanjuan
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{Datelike, Duration, Local, NaiveDate};
use flate2::read::DeflateDecoder;
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::HashMap;
use std::io::Read;

pub const MAX_FILES_IMPORTACIO: usize = 5000;

/// Error de lectura: la clau del missatge (es tradueix fora)
#[derive(Debug)]
pub struct ErrorFull(pub &'static str, pub Option<String>);

type R<T> = std::result::Result<T, ErrorFull>;

fn err_llegir() -> ErrorFull {
    ErrorFull("imp.err_llegir", None)
}

/// Llig un fitxer i retorna les files (sense les buides)
pub fn llig_full(dades: &[u8], nom: &str) -> R<Vec<Vec<String>>> {
    let ext = nom.rsplit('.').next().unwrap_or("").to_lowercase();
    let zip = dades.starts_with(b"PK\x03\x04");
    let files = if ext == "ods" || (ext != "xlsx" && zip && es_ods(dades)) {
        llig_ods(dades)?
    } else if ext == "xlsx" || zip {
        llig_xlsx(dades)?
    } else if ext == "xls" || dades.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        return Err(ErrorFull("imp.err_format_antic", None));
    } else {
        llig_csv(dades)
    };
    let files: Vec<Vec<String>> = files.into_iter().filter(|f| f.iter().any(|c| !c.trim().is_empty())).collect();
    if files.len() > MAX_FILES_IMPORTACIO + 1 {
        return Err(ErrorFull("imp.err_massa", Some(MAX_FILES_IMPORTACIO.to_string())));
    }
    Ok(files)
}

/// Windows-1252 (Excel en Windows guarda així el CSV)
fn de_windows1252(b: &[u8]) -> String {
    const ALTS: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•',
        '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
    ];
    b.iter()
        .map(|&c| {
            if (0x80..0xA0).contains(&c) {
                ALTS[(c - 0x80) as usize]
            } else {
                c as char
            }
        })
        .collect()
}

pub fn llig_csv(dades: &[u8]) -> Vec<Vec<String>> {
    let text = if let Some(r) = dades.strip_prefix(b"\xEF\xBB\xBF") {
        String::from_utf8_lossy(r).to_string()
    } else if dades.starts_with(b"\xFF\xFE") || dades.starts_with(b"\xFE\xFF") {
        let le = dades.starts_with(b"\xFF\xFE");
        let u: Vec<u16> = (2..dades.len().saturating_sub(1))
            .step_by(2)
            .map(|i| {
                let c = [dades[i], dades[i + 1]];
                if le {
                    u16::from_le_bytes(c)
                } else {
                    u16::from_be_bytes(c)
                }
            })
            .collect();
        String::from_utf16_lossy(&u)
    } else {
        match std::str::from_utf8(dades) {
            Ok(s) => s.to_string(),
            Err(_) => de_windows1252(dades),
        }
    };
    let primera = text.lines().next().unwrap_or("");
    // El separador que més apareix a la primera línia (en cas d'empat, el primer de la llista)
    let mut sep = ';';
    let mut max = 0;
    for s in [';', ',', '\t', '|'] {
        let n = primera.matches(s).count();
        if n > max {
            max = n;
            sep = s;
        }
    }
    let mut files = vec![];
    let mut fila: Vec<String> = vec![];
    let mut camp = String::new();
    let mut cometes = false;
    let mut cs = text.chars().peekable();
    let mut algo = false;
    while let Some(c) = cs.next() {
        if cometes {
            if c == '"' {
                if cs.peek() == Some(&'"') {
                    camp.push('"');
                    cs.next();
                } else {
                    cometes = false;
                }
            } else {
                camp.push(c);
            }
            continue;
        }
        match c {
            '"' if camp.is_empty() => {
                cometes = true;
                algo = true;
            }
            c if c == sep => {
                fila.push(camp.trim().to_string());
                camp.clear();
                algo = true;
            }
            '\r' | '\n' => {
                if c == '\r' && cs.peek() == Some(&'\n') {
                    cs.next();
                }
                if algo || !camp.is_empty() {
                    fila.push(camp.trim().to_string());
                    files.push(std::mem::take(&mut fila));
                }
                camp.clear();
                algo = false;
                if files.len() > MAX_FILES_IMPORTACIO + 1 {
                    return files;
                }
            }
            c => {
                camp.push(c);
                algo = true;
            }
        }
    }
    if algo || !camp.is_empty() {
        fila.push(camp.trim().to_string());
        files.push(fila);
    }
    files
}

/// Entrades d'un zip: nom → contingut (només les que es demanen)
pub fn llig_zip(d: &[u8], noms: &[&str]) -> R<HashMap<String, Vec<u8>>> {
    let fi = d.windows(4).rposition(|w| w == b"PK\x05\x06").ok_or_else(err_llegir)?;
    let u16a = |p: usize| -> R<usize> {
        d.get(p..p + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
            .ok_or_else(err_llegir)
    };
    let u32a = |p: usize| -> R<usize> {
        d.get(p..p + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
            .ok_or_else(err_llegir)
    };
    let total = u16a(fi + 10)?;
    let mut p = u32a(fi + 16)?;
    let mut res = HashMap::new();
    for _ in 0..total {
        if d.get(p..p + 4) != Some(b"PK\x01\x02") {
            break;
        }
        let metode = u16a(p + 10)?;
        let comprimit = u32a(p + 20)?;
        let (ln, le, lc) = (u16a(p + 28)?, u16a(p + 30)?, u16a(p + 32)?);
        let local = u32a(p + 42)?;
        let nom = String::from_utf8_lossy(d.get(p + 46..p + 46 + ln).ok_or_else(err_llegir)?).to_string();
        p += 46 + ln + le + lc;
        if !noms.contains(&nom.as_str()) {
            continue;
        }
        let (lnl, lel) = (u16a(local + 26)?, u16a(local + 28)?);
        let ini = local + 30 + lnl + lel;
        let cru = d.get(ini..ini + comprimit).ok_or_else(err_llegir)?;
        let dades = match metode {
            0 => cru.to_vec(),
            8 => {
                let mut v = vec![];
                DeflateDecoder::new(cru)
                    .take(200 * 1024 * 1024)
                    .read_to_end(&mut v)
                    .map_err(|_| err_llegir())?;
                v
            }
            _ => return Err(err_llegir()),
        };
        res.insert(nom, dades);
    }
    Ok(res)
}

fn es_ods(d: &[u8]) -> bool {
    llig_zip(d, &["mimetype"])
        .ok()
        .and_then(|m| {
            m.get("mimetype").map(|x| {
                String::from_utf8_lossy(x)
                    .trim()
                    .starts_with("application/vnd.oasis.opendocument.spreadsheet")
            })
        })
        .unwrap_or(false)
}

/// «A» → 0, «AB» → 27
pub fn columna_index(lletres: &str) -> usize {
    let n = lletres
        .bytes()
        .filter(u8::is_ascii_alphabetic)
        .fold(0usize, |n, l| n * 26 + (l.to_ascii_uppercase() - b'A' + 1) as usize);
    n.saturating_sub(1)
}

fn atribut(e: &quick_xml::events::BytesStart, nom: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.into_inner() == nom || a.key.local_name().into_inner() == nom)
        .and_then(|a| a.normalized_value(quick_xml::XmlVersion::Implicit1_0).ok().map(|v| v.to_string()))
}

/// Text d'una referència: &amp; &lt;… o &#NN;
pub(crate) fn referencia(r: &quick_xml::events::BytesRef) -> String {
    if let Ok(Some(c)) = r.resolve_char_ref() {
        return c.to_string();
    }
    match r.clone().into_inner().as_ref() {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        _ => "",
    }
    .to_string()
}

fn sense_dtd(x: &[u8]) -> R<()> {
    // Sense DTD: evita entitats externes
    if x.windows(9).any(|w| w.eq_ignore_ascii_case(b"<!DOCTYPE")) {
        Err(err_llegir())
    } else {
        Ok(())
    }
}

/// Número sense exponent: «6.00123456E8» → «600123456»
fn numero_net(v: &str) -> String {
    match v.parse::<f64>() {
        Ok(f) if (v.contains(['e', 'E'])) && f == f.floor() && f.abs() < 1e15 => format!("{f:.0}"),
        _ => v.to_string(),
    }
}

/// Primer full d'un .xlsx com a files de cadenes
pub fn llig_xlsx(d: &[u8]) -> R<Vec<Vec<String>>> {
    let base = llig_zip(d, &["xl/workbook.xml", "xl/_rels/workbook.xml.rels", "xl/sharedStrings.xml"])?;
    let mut full = "xl/worksheets/sheet1.xml".to_string();
    // El primer full del llibre (pot no ser sheet1.xml)
    if let (Some(wb), Some(rels)) = (base.get("xl/workbook.xml"), base.get("xl/_rels/workbook.xml.rels")) {
        sense_dtd(wb)?;
        sense_dtd(rels)?;
        let mut rid = None;
        let mut r = Reader::from_reader(wb.as_slice());
        let mut buf = vec![];
        loop {
            match r.read_event_into(&mut buf) {
                Ok(Event::Start(e) | Event::Empty(e)) if e.local_name().into_inner() == "sheet" => {
                    rid = atribut(&e, "id");
                    break;
                }
                Ok(Event::Eof) | Err(_) => break,
                _ => {}
            }
            buf.clear();
        }
        if let Some(rid) = rid {
            let mut r = Reader::from_reader(rels.as_slice());
            loop {
                match r.read_event_into(&mut buf) {
                    Ok(Event::Start(e) | Event::Empty(e)) if e.local_name().into_inner() == "Relationship" => {
                        if atribut(&e, "Id").as_deref() == Some(&rid) {
                            if let Some(t) = atribut(&e, "Target") {
                                let t = t.trim_start_matches('/');
                                full = if t.starts_with("xl/") { t.to_string() } else { format!("xl/{t}") };
                            }
                        }
                    }
                    Ok(Event::Eof) | Err(_) => break,
                    _ => {}
                }
                buf.clear();
            }
        }
    }
    // Textos compartits
    let mut compartides: Vec<String> = vec![];
    if let Some(ss) = base.get("xl/sharedStrings.xml") {
        sense_dtd(ss)?;
        let mut r = Reader::from_reader(ss.as_slice());
        let mut buf = vec![];
        let (mut dins_t, mut actual, mut dins_si, mut dins_rph) = (false, String::new(), false, false);
        loop {
            match r.read_event_into(&mut buf) {
                Ok(Event::Start(e)) => match e.local_name().into_inner() {
                    "si" => {
                        dins_si = true;
                        actual.clear();
                    }
                    "rPh" => dins_rph = true,
                    "t" if dins_si && !dins_rph => dins_t = true,
                    _ => {}
                },
                Ok(Event::Empty(e)) if e.local_name().into_inner() == "si" => compartides.push(String::new()),
                Ok(Event::Text(t)) if dins_t => actual.push_str(&t.xml10_content()),
                Ok(Event::GeneralRef(r)) if dins_t => actual.push_str(&referencia(&r)),
                Ok(Event::CData(t)) if dins_t => actual.push_str(&t.into_inner()),
                Ok(Event::End(e)) => match e.local_name().into_inner() {
                    "t" => dins_t = false,
                    "rPh" => dins_rph = false,
                    "si" => {
                        dins_si = false;
                        compartides.push(std::mem::take(&mut actual));
                    }
                    _ => {}
                },
                Ok(Event::Eof) => break,
                Err(_) => return Err(err_llegir()),
                _ => {}
            }
            buf.clear();
        }
    }
    let xml = llig_zip(d, &[&full])?.remove(&full).ok_or_else(err_llegir)?;
    sense_dtd(&xml)?;
    let mut r = Reader::from_reader(xml.as_slice());
    let mut buf = vec![];
    let mut files = vec![];
    let mut fila: HashMap<usize, String> = HashMap::new();
    let (mut col, mut tipus, mut valor, mut dins_v) = (0usize, String::new(), String::new(), false);
    let mut seguent_col = 0usize;
    loop {
        match r.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => match e.local_name().into_inner() {
                "row" => {
                    fila.clear();
                    seguent_col = 0;
                }
                "c" => {
                    col = atribut(&e, "r")
                        .map(|r| columna_index(&r.chars().filter(|c| c.is_ascii_alphabetic()).collect::<String>()))
                        .unwrap_or(seguent_col);
                    tipus = atribut(&e, "t").unwrap_or_default();
                    valor.clear();
                }
                "v" | "t" => dins_v = true,
                _ => {}
            },
            Ok(Event::Empty(e)) if e.local_name().into_inner() == "c" => {
                col = atribut(&e, "r")
                    .map(|r| columna_index(&r.chars().filter(|c| c.is_ascii_alphabetic()).collect::<String>()))
                    .unwrap_or(seguent_col);
                seguent_col = col + 1;
            }
            Ok(Event::Text(t)) if dins_v => valor.push_str(&t.xml10_content()),
            Ok(Event::GeneralRef(r)) if dins_v => valor.push_str(&referencia(&r)),
            Ok(Event::End(e)) => match e.local_name().into_inner() {
                "v" | "t" => dins_v = false,
                "c" => {
                    let v = match tipus.as_str() {
                        "s" => valor
                            .trim()
                            .parse::<usize>()
                            .ok()
                            .and_then(|i| compartides.get(i).cloned())
                            .unwrap_or_default(),
                        "inlineStr" | "str" => valor.clone(),
                        "b" => {
                            if valor.trim() == "1" {
                                "1".into()
                            } else {
                                "0".into()
                            }
                        }
                        _ => numero_net(valor.trim()),
                    };
                    fila.insert(col, v.trim().to_string());
                    seguent_col = col + 1;
                }
                "row" => {
                    if let Some(&max) = fila.keys().max() {
                        files.push((0..=max).map(|i| fila.get(&i).cloned().unwrap_or_default()).collect());
                    }
                    if files.len() > MAX_FILES_IMPORTACIO + 1 {
                        break;
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(_) => return Err(err_llegir()),
            _ => {}
        }
        buf.clear();
    }
    Ok(files)
}

/// Primer full d'un .ods. Les cel·les repetides es despleguen, però no les buides del final (LibreOffice en guarda milers)
pub fn llig_ods(d: &[u8]) -> R<Vec<Vec<String>>> {
    let xml = llig_zip(d, &["content.xml"])?.remove("content.xml").ok_or_else(err_llegir)?;
    sense_dtd(&xml)?;
    let mut r = Reader::from_reader(xml.as_slice());
    let mut buf = vec![];
    let mut files: Vec<Vec<String>> = vec![];
    let (mut dins_taula, mut acabat) = (false, false);
    let mut fila: Vec<String> = vec![];
    let mut rep_fila = 1usize;
    let (mut cela_valor, mut rep_col, mut paragrafs, mut dins_p, mut text_p): (Option<String>, usize, Vec<String>, usize, String) =
        (None, 1, vec![], 0, String::new());
    let mut dins_cela = false;
    let tanca_cela = |fila: &mut Vec<String>, v: String, rep: usize| {
        for _ in 0..rep {
            fila.push(v.trim().to_string());
        }
    };
    loop {
        let ev = r.read_event_into(&mut buf);
        match ev {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let buida = matches!(ev, Ok(Event::Empty(_)));
                let nom = e.local_name();
                match nom.as_ref() {
                    "table" if !acabat => dins_taula = true,
                    "table-row" if dins_taula => {
                        fila.clear();
                        rep_fila = atribut(e, "number-rows-repeated").and_then(|x| x.parse().ok()).unwrap_or(1);
                        if buida {
                            files.push(vec![]);
                        }
                    }
                    "table-cell" | "covered-table-cell" if dins_taula => {
                        rep_col = atribut(e, "number-columns-repeated")
                            .and_then(|x| x.parse().ok())
                            .unwrap_or(1)
                            .clamp(1, 1000);
                        let tipus = atribut(e, "value-type").unwrap_or_default();
                        cela_valor = match tipus.as_str() {
                            "date" => atribut(e, "date-value").map(|v| v.chars().take(10).collect()),
                            "float" | "percentage" | "currency" => atribut(e, "value").map(|v| match v.parse::<f64>() {
                                Ok(f) if f == f.floor() && f.abs() < 1e15 => format!("{f:.0}"),
                                _ => v,
                            }),
                            "boolean" => atribut(e, "boolean-value").map(|v| if v == "true" { "1".into() } else { "0".into() }),
                            _ => None,
                        };
                        paragrafs.clear();
                        if buida {
                            tanca_cela(&mut fila, cela_valor.take().unwrap_or_default(), rep_col);
                        } else {
                            dins_cela = true;
                        }
                    }
                    "p" if dins_cela => {
                        if buida {
                            paragrafs.push(String::new());
                        } else {
                            dins_p += 1;
                            text_p.clear();
                        }
                    }
                    "s" if dins_p > 0 => {
                        let n = atribut(e, "c").and_then(|x| x.parse().ok()).unwrap_or(1usize).min(100);
                        text_p.push_str(&" ".repeat(n));
                    }
                    "tab" if dins_p > 0 => text_p.push('\t'),
                    "line-break" if dins_p > 0 => text_p.push('\n'),
                    _ => {}
                }
            }
            Ok(Event::Text(t)) if dins_p > 0 => text_p.push_str(&t.xml10_content()),
            Ok(Event::GeneralRef(r)) if dins_p > 0 => text_p.push_str(&referencia(&r)),
            Ok(Event::End(e)) => match e.local_name().into_inner() {
                "p" if dins_p > 0 => {
                    dins_p -= 1;
                    paragrafs.push(std::mem::take(&mut text_p));
                }
                "table-cell" | "covered-table-cell" if dins_cela => {
                    dins_cela = false;
                    let v = cela_valor.take().unwrap_or_else(|| paragrafs.join("\n"));
                    tanca_cela(&mut fila, v, rep_col);
                }
                "table-row" if dins_taula => {
                    while fila.last().is_some_and(|x| x.is_empty()) {
                        fila.pop();
                    }
                    if fila.is_empty() {
                        files.push(vec![]);
                    } else {
                        for _ in 0..rep_fila.clamp(1, MAX_FILES_IMPORTACIO + 2) {
                            files.push(fila.clone());
                        }
                    }
                    if files.len() > MAX_FILES_IMPORTACIO + 1 {
                        break;
                    }
                }
                "table" if dins_taula => {
                    dins_taula = false;
                    acabat = true;
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(_) => return Err(err_llegir()),
            _ => {}
        }
        buf.clear();
    }
    if !acabat && files.is_empty() {
        return Err(err_llegir());
    }
    Ok(files)
}

/// Data d'un full de càlcul: 31/12/2010, 31-12-10, 2010-12-31, 31.12.2010 o número de sèrie d'Excel
pub fn data_importada(v: &str) -> Option<String> {
    let v = v.trim();
    if v.is_empty() {
        return None;
    }
    let re_serie = regex::Regex::new(r"^\d{4,5}(\.\d+)?$").unwrap();
    if re_serie.is_match(v) {
        let f: f64 = v.parse().ok()?;
        if f > 1000.0 && f < 80000.0 {
            let d = NaiveDate::from_ymd_opt(1899, 12, 30)? + Duration::days(f.round() as i64);
            return Some(d.format("%Y-%m-%d").to_string());
        }
    }
    let iso = regex::Regex::new(r"^(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})").unwrap();
    let eur = regex::Regex::new(r"^(\d{1,2})[-/.](\d{1,2})[-/.](\d{2,4})$").unwrap();
    let (a, m, d) = if let Some(c) = iso.captures(v) {
        (c[1].parse::<i32>().ok()?, c[2].parse::<u32>().ok()?, c[3].parse::<u32>().ok()?)
    } else {
        let c = eur.captures(v)?;
        let mut a: i32 = c[3].parse().ok()?;
        if a < 100 {
            let ara = Local::now().year() % 100;
            a += if a > ara { 1900 } else { 2000 };
        }
        (a, c[2].parse().ok()?, c[1].parse().ok()?)
    };
    NaiveDate::from_ymd_opt(a, m, d).map(|x| x.format("%Y-%m-%d").to_string())
}

/// Text en minúscules i sense accents, per a comparar noms i capçaleres (com normalitza_text de PHP)
pub fn normalitza_text(s: &str) -> String {
    let s: String = s
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            'à' | 'á' => Some('a'),
            'è' | 'é' => Some('e'),
            'ì' | 'í' | 'ï' => Some('i'),
            'ò' | 'ó' => Some('o'),
            'ù' | 'ú' | 'ü' => Some('u'),
            'ç' => Some('c'),
            'ñ' => Some('n'),
            '·' | 'º' | 'ª' => None,
            'ŀ' => Some('l'),
            c => Some(c),
        })
        .collect();
    let mut out = String::new();
    let mut espai = false;
    for c in s.chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            if espai && !out.is_empty() {
                out.push(' ');
            }
            espai = false;
            out.push(c);
        } else {
            espai = true;
        }
    }
    out
}

pub fn normalitza_document(d: &str) -> String {
    d.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_uppercase()
}

#[cfg(test)]
mod proves {
    use super::*;

    #[test]
    fn csv_amb_cometes_i_separador() {
        let f = llig_csv("\u{feff}Nom;Cognoms;\"Notes; i més\"\nAnna;\"Puig \"\"la Gran\"\"\";\"dues\nlínies\"\n".as_bytes());
        assert_eq!(f.len(), 2);
        assert_eq!(f[1][1], "Puig \"la Gran\"");
        assert_eq!(f[1][2], "dues\nlínies");
        let f = llig_csv(b"a,b,c\n1,2,3\n");
        assert_eq!(f[1], vec!["1", "2", "3"]);
        // Windows-1252
        let f = llig_csv(b"Nom;Poblaci\xf3\nJos\xe9;Vila-real\n");
        assert_eq!(f[0][1], "Població");
        assert_eq!(f[1][0], "José");
    }

    #[test]
    fn dates_i_textos() {
        assert_eq!(data_importada("31/12/2010").as_deref(), Some("2010-12-31"));
        assert_eq!(data_importada("2010-12-31").as_deref(), Some("2010-12-31"));
        assert_eq!(data_importada("45292").as_deref(), Some("2024-01-01"));
        assert_eq!(data_importada("31/02/2010"), None);
        assert_eq!(normalitza_text("  Núm. d'Arxiu  "), "num d arxiu");
        assert_eq!(normalitza_text("Col·legi"), "collegi");
        assert_eq!(columna_index("AB"), 27);
    }

    #[test]
    fn xlsx_fet_per_compas() {
        // Un llibre fet amb el nostre xlsx es llig bé (zip, textos en línia i números)
        let mut f = crate::xlsx::FullXlsx {
            nom: "Full".into(),
            ..Default::default()
        };
        f.posa(1, 1, crate::xlsx::Valor::Text("Nom".into()), 0);
        f.posa(1, 2, crate::xlsx::Valor::Text("Telèfon".into()), 0);
        f.posa(2, 1, crate::xlsx::Valor::Text("Anna".into()), 0);
        f.posa(2, 2, crate::xlsx::Valor::Num(600123456.0), 0);
        let x = crate::xlsx::llibre(&[f], "prova");
        let files = llig_full(&x, "prova.xlsx").unwrap();
        assert_eq!(files, vec![vec!["Nom", "Telèfon"], vec!["Anna", "600123456"]]);
    }
}
