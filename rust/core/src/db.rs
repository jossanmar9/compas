// Base de dades SQLite: l'esquema és a esquema.sql (és el mateix de la versió 2, i per això les seues dades s'obrin sense convertir-les)
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::error::Result;
use regex::Regex;
use rusqlite::{params, Connection, OptionalExtension};
use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::Path;

/// L'esquema és el de la versió PHP: les dues versions treballen amb la mateixa base de dades
pub const ESQUEMA: &str = include_str!("../esquema.sql");

pub fn obri(fitxer: &Path) -> Result<Connection> {
    let conn = Connection::open(fitxer)?;
    prepara(conn)
}

pub fn en_memoria() -> Result<Connection> {
    prepara(Connection::open_in_memory()?)
}

fn prepara(conn: Connection) -> Result<Connection> {
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")?;
    // WAL no es pot en memòria: s'ignora l'error
    let _ = conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()));
    conn.create_collation("ALFA", compara_alfa)?;
    // CLAU(text): minúscules i sense accents, per a buscar sense haver de posar-ne («alvarez» troba «Àlvarez»)
    conn.create_scalar_function(
        "CLAU",
        1,
        rusqlite::functions::FunctionFlags::SQLITE_UTF8 | rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| Ok(ctx.get::<Option<String>>(0)?.map(|s| clau_alfabetica(&s))),
    )?;
    actualitza_esquema(&conn)?;
    Ok(conn)
}

/// Taules i índexs que falten i columnes noves. No toca «user_version»: si després s'obri amb la versió PHP,
/// esta fa les seues migracions com sempre.
fn actualitza_esquema(conn: &Connection) -> Result<()> {
    conn.execute_batch("BEGIN")?;
    let r = (|| -> Result<()> {
        // Primer les columnes que falten en taules que ja existeixen (els índexs nous poden necessitar-les)
        afig_columnes(conn)?;
        conn.execute_batch(ESQUEMA)?;
        sembra_rols(conn)?;
        // Com bootstrap.php: les dades inicials que no tenen les bases de dades d'abans
        if conn.query_row("SELECT COUNT(*) FROM usuaris", [], |r| r.get::<_, i64>(0))? > 0 {
            let idioma = config(conn, "idioma")?.unwrap_or_else(|| "ca".into());
            sembra_formes_pagament(conn, &idioma)?;
            sembra_categories_caixa(conn)?;
            migra_talonaris(conn)?;
        }
        Ok(())
    })();
    match r {
        Ok(()) => {
            conn.execute_batch("COMMIT")?;
            Ok(())
        }
        Err(e) => {
            let _ = conn.execute_batch("ROLLBACK");
            Err(e)
        }
    }
}

/// Les columnes de cada taula segons esquema.sql: (taula, [(columna, definició)])
pub fn columnes_esquema() -> Vec<(String, Vec<(String, String)>)> {
    let sense_comentaris: String = ESQUEMA
        .lines()
        .map(|l| match l.find("--") {
            Some(i) => &l[..i],
            None => l,
        })
        .collect::<Vec<_>>()
        .join("\n");
    let re = Regex::new(r"(?is)CREATE\s+TABLE\s+IF\s+NOT\s+EXISTS\s+(\w+)\s*\(").unwrap();
    let mut taules = Vec::new();
    for c in re.captures_iter(&sense_comentaris) {
        let nom = c[1].to_string();
        let inici = c.get(0).unwrap().end();
        // El cos fins al parèntesi que tanca
        let mut prof = 1;
        let mut fi = inici;
        for (i, ch) in sense_comentaris[inici..].char_indices() {
            match ch {
                '(' => prof += 1,
                ')' => {
                    prof -= 1;
                    if prof == 0 {
                        fi = inici + i;
                        break;
                    }
                }
                _ => {}
            }
        }
        let cos = &sense_comentaris[inici..fi];
        let mut parts = Vec::new();
        let mut prof = 0;
        let mut actual = String::new();
        for ch in cos.chars() {
            match ch {
                '(' => {
                    prof += 1;
                    actual.push(ch)
                }
                ')' => {
                    prof -= 1;
                    actual.push(ch)
                }
                ',' if prof == 0 => parts.push(std::mem::take(&mut actual)),
                _ => actual.push(ch),
            }
        }
        parts.push(actual);
        let mut cols = Vec::new();
        for p in parts {
            let p = p.split_whitespace().collect::<Vec<_>>().join(" ");
            if p.is_empty() {
                continue;
            }
            let primera = p.split(' ').next().unwrap_or("").to_uppercase();
            if ["PRIMARY", "UNIQUE", "FOREIGN", "CHECK", "CONSTRAINT"].contains(&primera.as_str()) {
                continue;
            }
            let (col, def) = p.split_once(' ').unwrap_or((&p, ""));
            cols.push((col.to_string(), def.to_string()));
        }
        taules.push((nom, cols));
    }
    taules
}

/// Una definició de columna que SQLite accepta en ALTER TABLE ADD COLUMN
fn definicio_afegible(def: &str) -> String {
    let mut d = def.to_string();
    for re in [r"(?i)\bPRIMARY\s+KEY\b", r"(?i)\bUNIQUE\b", r"(?i)\bCOLLATE\s+\w+"] {
        d = Regex::new(re).unwrap().replace_all(&d, "").to_string();
    }
    // Un valor per defecte amb una expressió (datetime('now')…) no es pot afegir
    let re_expr = Regex::new(r"(?i)\bDEFAULT\s*\((?:[^()]|\([^()]*\))*\)").unwrap();
    d = re_expr.replace_all(&d, "").to_string();
    if Regex::new(r"(?i)\bNOT\s+NULL\b").unwrap().is_match(&d) && !Regex::new(r"(?i)\bDEFAULT\b").unwrap().is_match(&d) {
        d = Regex::new(r"(?i)\bNOT\s+NULL\b").unwrap().replace_all(&d, "").to_string();
    }
    d.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn afig_columnes(conn: &Connection) -> Result<()> {
    for (taula, cols) in columnes_esquema() {
        let existeix: bool = conn
            .query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?", [&taula], |_| {
                Ok(true)
            })
            .optional()?
            .unwrap_or(false);
        if !existeix {
            continue;
        }
        let mut st = conn.prepare(&format!("PRAGMA table_info({taula})"))?;
        let teniu: HashSet<String> = st
            .query_map([], |r| r.get::<_, String>(1))?
            .collect::<std::result::Result<_, _>>()?;
        for (col, def) in cols {
            if !teniu.contains(&col) {
                conn.execute_batch(&format!("ALTER TABLE {taula} ADD COLUMN {col} {}", definicio_afegible(&def)))?;
            }
        }
    }
    Ok(())
}

/* ---------------- Rols i capacitats (com src/capacitats.php) ---------------- */

pub const NOMES_ADMIN: [&str; 4] = ["usuaris.manage", "config.manage", "auditoria.view", "copia.restaura"];

pub fn totes_capacitats() -> Vec<&'static str> {
    vec![
        "persones.view",
        "persones.edit",
        "socis.view",
        "socis.edit",
        "escola.view",
        "escola.edit",
        "escola.notes",
        "agrupacions.view",
        "agrupacions.edit",
        "instruments.view",
        "instruments.edit",
        "economia.view",
        "economia.edit",
        "societat.view",
        "societat.edit",
        "copia.manage",
        "dades.exporta",
        "usuaris.manage",
        "config.manage",
        "auditoria.view",
        "copia.restaura",
    ]
}

pub fn rols_per_defecte() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        ("admin", totes_capacitats()),
        (
            "administratiu",
            totes_capacitats().into_iter().filter(|c| !NOMES_ADMIN.contains(c)).collect(),
        ),
        (
            "consultor",
            vec![
                "consulta.limitada",
                "persones.view",
                "socis.view",
                "escola.view",
                "agrupacions.view",
                "instruments.view",
            ],
        ),
    ]
}

const VERSIO_ROLS: &str = "rols-8";

fn sembra_rols(conn: &Connection) -> Result<()> {
    if config(conn, "versio_rols")?.as_deref() == Some(VERSIO_ROLS) {
        return Ok(());
    }
    for (clau, caps) in rols_per_defecte() {
        conn.execute("INSERT OR IGNORE INTO rols(clau, nom) VALUES(?, NULL)", [clau])?;
        let id: i64 = conn.query_row("SELECT id FROM rols WHERE clau = ?", [clau], |r| r.get(0))?;
        conn.execute("DELETE FROM rol_capacitats WHERE rol_id = ?", [id])?;
        for c in caps {
            conn.execute("INSERT INTO rol_capacitats(rol_id, capacitat) VALUES(?, ?)", params![id, c])?;
        }
    }
    desa_config(conn, "versio_rols", Some(VERSIO_ROLS))
}

/// Tipus de soci inicials (com sembra_tipus_socis de PHP)
pub fn sembra_tipus_socis(conn: &Connection, idioma: &str) -> Result<()> {
    if config(conn, "tipus_socis_inicials")?.is_some() {
        return Ok(());
    }
    let noms: [(&str, &str); 4] = if idioma == "es" {
        [
            ("ordinari", "Ordinario"),
            ("protector", "Protector"),
            ("juvenil", "Juvenil"),
            ("honorari", "De honor"),
        ]
    } else {
        [
            ("ordinari", "Ordinari"),
            ("protector", "Protector"),
            ("juvenil", "Juvenil"),
            ("honorari", "D'honor"),
        ]
    };
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM tipus_socis", [], |r| r.get(0))?;
    if n == 0 {
        for (i, (codi, nom)) in noms.iter().enumerate() {
            conn.execute(
                "INSERT INTO tipus_socis(nom, ordre, full_alta, codi) VALUES(?, ?, ?, ?)",
                params![nom, (i as i64 + 1) * 10, if *codi == "honorari" { 0 } else { 1 }, codi],
            )?;
        }
    }
    desa_config(conn, "tipus_socis_inicials", Some("1"))
}

/* ---------------- Configuració ---------------- */

pub fn config(conn: &Connection, clau: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row("SELECT valor FROM config WHERE clau = ?", [clau], |r| r.get::<_, Option<String>>(0))
        .optional()?
        .flatten())
}

pub fn desa_config(conn: &Connection, clau: &str, valor: Option<&str>) -> Result<()> {
    match valor {
        Some(v) => conn.execute(
            "INSERT INTO config(clau, valor) VALUES(?, ?) ON CONFLICT(clau) DO UPDATE SET valor = excluded.valor",
            params![clau, v],
        )?,
        None => conn.execute("DELETE FROM config WHERE clau = ?", [clau])?,
    };
    Ok(())
}

/* ---------------- Ordre alfabètic «com les persones» (COLLATE ALFA) ---------------- */

/// Sense majúscules ni accents (Àlex va amb la A); la ñ després de la n
pub fn clau_alfabetica(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.trim().to_lowercase().chars() {
        match c {
            'à' | 'á' => out.push('a'),
            'è' | 'é' => out.push('e'),
            'ì' | 'í' | 'ï' => out.push('i'),
            'ò' | 'ó' => out.push('o'),
            'ù' | 'ú' | 'ü' => out.push('u'),
            'ç' => out.push('c'),
            'ñ' => out.push_str("n~"),
            '·' | '\'' | '’' => {}
            'ŀ' => out.push('l'),
            _ => out.push(c),
        }
    }
    out
}

/// Ordre natural: 2 abans que 10, INV-9 abans que INV-10 (com strnatcmp de PHP)
pub fn natural(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.as_bytes(), b.as_bytes());
    loop {
        match (x.first(), y.first()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let nx = x.iter().take_while(|c| c.is_ascii_digit()).count();
                let ny = y.iter().take_while(|c| c.is_ascii_digit()).count();
                let (dx, dy) = (&x[..nx], &y[..ny]);
                let tx = dx.iter().skip_while(|c| **c == b'0').count();
                let ty = dy.iter().skip_while(|c| **c == b'0').count();
                let o = tx.cmp(&ty).then_with(|| dx[nx - tx..].cmp(&dy[ny - ty..]));
                if o != Ordering::Equal {
                    return o;
                }
                x = &x[nx..];
                y = &y[ny..];
            }
            (Some(c), Some(d)) => {
                if c != d {
                    return c.cmp(d);
                }
                x = &x[1..];
                y = &y[1..];
            }
        }
    }
}

pub fn compara_alfa(a: &str, b: &str) -> Ordering {
    natural(&clau_alfabetica(a), &clau_alfabetica(b)).then_with(|| a.cmp(b))
}

/// Categories del llibre de caixa per a començar (com CATEGORIES_CAIXA de PHP)
pub const CATEGORIES_CAIXA: [&str; 16] = [
    "quotes",
    "escola",
    "loteria",
    "subvencions",
    "actuacions",
    "donatius",
    "instruments",
    "material",
    "personal",
    "lloguers",
    "subministraments",
    "assegurances",
    "federacio",
    "desplacaments",
    "comissions",
    "altres_moviments",
];
/// Les que posen soles els rebuts, les remeses, la loteria i les subvencions: es poden canviar de nom, però no eliminar
pub const CATEGORIES_CAIXA_AUTOMATIQUES: [&str; 5] = ["quotes", "escola", "loteria", "subvencions", "altres_moviments"];

pub fn sembra_categories_caixa(conn: &Connection) -> Result<()> {
    if config(conn, "categories_caixa_inicials")?.is_some() {
        return Ok(());
    }
    if conn.query_row("SELECT COUNT(*) FROM categories_caixa", [], |r| r.get::<_, i64>(0))? == 0 {
        for (i, codi) in CATEGORIES_CAIXA.iter().enumerate() {
            conn.execute(
                "INSERT INTO categories_caixa(codi, ordre, automatica) VALUES(?, ?, ?)",
                params![codi, (i as i64 + 1) * 10, CATEGORIES_CAIXA_AUTOMATIQUES.contains(codi) as i64],
            )?;
        }
        conn.execute(
            "INSERT OR IGNORE INTO categories_caixa(codi, nom, ordre) SELECT DISTINCT categoria, categoria, 9999 FROM moviments WHERE categoria IS NOT NULL",
            [],
        )?;
    }
    desa_config(conn, "categories_caixa_inicials", Some("1"))
}

/// Formes de pagament inicials: efectiu a la caixa; Bizum i transferència al banc
pub fn sembra_formes_pagament(conn: &Connection, idioma: &str) -> Result<()> {
    if config(conn, "formes_pagament_inicials")?.is_some() {
        return Ok(());
    }
    if conn.query_row("SELECT COUNT(*) FROM formes_pagament", [], |r| r.get::<_, i64>(0))? == 0 {
        let es = idioma == "es";
        let formes = [
            ("efectiu", if es { "Efectivo" } else { "Efectiu" }, "caixa"),
            ("bizum", "Bizum", "banc"),
            ("transferencia", if es { "Transferencia" } else { "Transferència" }, "banc"),
        ];
        for (i, (codi, nom, compte)) in formes.iter().enumerate() {
            conn.execute(
                "INSERT INTO formes_pagament(nom, compte, ordre, codi) VALUES(?, ?, ?, ?)",
                params![nom, compte, (i as i64 + 1) * 10, codi],
            )?;
        }
    }
    desa_config(conn, "formes_pagament_inicials", Some("1"))
}

/// Fins a la 2.7.2 cada talonari anava sencer a una persona: cada talonari repartit passa a ser una entrega (com migra_talonaris de PHP)
pub fn migra_talonaris(conn: &Connection) -> Result<()> {
    if config(conn, "talonaris_migrats")?.is_some() {
        return Ok(());
    }
    if conn.query_row("SELECT COUNT(*) FROM loteria_entregues", [], |r| r.get::<_, i64>(0))? == 0 {
        let efectiu: Option<i64> = conn
            .query_row("SELECT id FROM formes_pagament WHERE codi = 'efectiu'", [], |r| r.get(0))
            .optional()?;
        conn.execute(
            "INSERT INTO loteria_entregues(loteria_id, persona_id, data_entrega, participacions, des_de, fins_a, tornades, import_pagat, \
             forma_pagament_id, data_pagament, observacions) \
             SELECT t.loteria_id, t.persona_id, t.data_entrega, lo.participacions_talonari, (t.numero - 1) * lo.participacions_talonari + 1, \
             t.numero * lo.participacions_talonari, t.tornades, t.import_liquidat, CASE WHEN t.import_liquidat IS NOT NULL THEN ?1 END, \
             t.data_liquidacio, t.observacions FROM talonaris t JOIN loteries lo ON lo.id = t.loteria_id \
             WHERE t.persona_id IS NOT NULL ORDER BY t.loteria_id, t.numero",
            [efectiu],
        )?;
        conn.execute(
            "UPDATE loteries SET talonaris = (SELECT MAX(numero) FROM talonaris t WHERE t.loteria_id = loteries.id) \
             WHERE talonaris IS NULL AND EXISTS (SELECT 1 FROM talonaris t WHERE t.loteria_id = loteries.id)",
            [],
        )?;
    }
    desa_config(conn, "talonaris_migrats", Some("1"))
}

#[cfg(test)]
mod proves {
    use super::*;

    #[test]
    fn ordre_alfabetic() {
        let mut v = vec!["Zoe", "Àlex", "alba", "Íñigo", "INV-10", "INV-9", "Ignasi"];
        v.sort_by(|a, b| compara_alfa(a, b));
        // La ñ va després de la n (com a la versió PHP): Íñigo després d'INV
        assert_eq!(v, vec!["alba", "Àlex", "Ignasi", "INV-9", "INV-10", "Íñigo", "Zoe"]);
    }

    #[test]
    fn esquema_complet() {
        let c = en_memoria().unwrap();
        let n: i64 = c
            .query_row("SELECT COUNT(*) FROM sqlite_master WHERE type = 'table'", [], |r| r.get(0))
            .unwrap();
        assert!(n >= 60, "taules: {n}");
        let caps: i64 = c.query_row("SELECT COUNT(*) FROM rol_capacitats", [], |r| r.get(0)).unwrap();
        assert!(caps > 30);
        let p = columnes_esquema().into_iter().find(|(t, _)| t == "persones").unwrap();
        assert!(p
            .1
            .iter()
            .any(|(c, d)| c == "consentiment_imatge" && d.contains("DEFAULT 'pendent'")));
    }

    #[test]
    fn afegible() {
        assert_eq!(definicio_afegible("TEXT DEFAULT (datetime('now','localtime'))"), "TEXT");
        assert_eq!(
            definicio_afegible("TEXT NOT NULL DEFAULT 'pendent'"),
            "TEXT NOT NULL DEFAULT 'pendent'"
        );
        assert_eq!(definicio_afegible("INTEGER NOT NULL"), "INTEGER");
        assert_eq!(definicio_afegible("TEXT NOT NULL UNIQUE COLLATE NOCASE"), "TEXT");
    }
}
