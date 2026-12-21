// Fulls d'Excel (.xlsx), com xlsx.php: el zip i l'XML es fan ací mateix. Només el que Compàs necessita:
// textos, números, fórmules, estils, cel·les combinades, llistes desplegables, format condicional i
// preparació per a imprimir. I els fulls d'assistència de les agrupacions.
// Copyright (C) 2026 José Vicente Sanjuan
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::documents::{nom_llista, Camps};
use crate::{Compas, Error, Result};
use chrono::{Datelike, Local, Timelike, Utc};
use flate2::write::DeflateEncoder;
use flate2::Compression;
use std::collections::BTreeMap;
use std::io::Write;

/// Un zip amb els fitxers donats, comprimits amb deflate
pub fn zip_crea(fitxers: &[(String, Vec<u8>)]) -> Vec<u8> {
    let ara = Local::now();
    let hora = ((ara.hour() << 11) | (ara.minute() << 5) | (ara.second() / 2)) as u16;
    let dia = ((((ara.year() - 1980).max(0) as u32) << 9) | (ara.month() << 5) | ara.day()) as u16;
    let (mut dades, mut central) = (Vec::new(), Vec::new());
    for (nom, contingut) in fitxers {
        let mut e = DeflateEncoder::new(Vec::new(), Compression::new(6));
        e.write_all(contingut).expect("deflate");
        let comprimit = e.finish().expect("deflate");
        let crc = crc32fast::hash(contingut);
        let posicio = dades.len() as u32;
        let le16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
        let le32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
        // Capçalera local
        dades.extend_from_slice(b"PK\x03\x04");
        for x in [20u16, 0x0800, 8, hora, dia] {
            le16(&mut dades, x);
        }
        for x in [crc, comprimit.len() as u32, contingut.len() as u32] {
            le32(&mut dades, x);
        }
        le16(&mut dades, nom.len() as u16);
        le16(&mut dades, 0);
        dades.extend_from_slice(nom.as_bytes());
        dades.extend_from_slice(&comprimit);
        // Directori central
        central.extend_from_slice(b"PK\x01\x02");
        for x in [20u16, 20, 0x0800, 8, hora, dia] {
            le16(&mut central, x);
        }
        for x in [crc, comprimit.len() as u32, contingut.len() as u32] {
            le32(&mut central, x);
        }
        for x in [nom.len() as u16, 0, 0, 0, 0] {
            le16(&mut central, x);
        }
        le32(&mut central, 0);
        le32(&mut central, posicio);
        central.extend_from_slice(nom.as_bytes());
    }
    let n = fitxers.len() as u16;
    let (mc, md) = (central.len() as u32, dades.len() as u32);
    dades.extend_from_slice(&central);
    dades.extend_from_slice(b"PK\x05\x06");
    for x in [0u16, 0, n, n] {
        dades.extend_from_slice(&x.to_le_bytes());
    }
    dades.extend_from_slice(&mc.to_le_bytes());
    dades.extend_from_slice(&md.to_le_bytes());
    dades.extend_from_slice(&0u16.to_le_bytes());
    dades
}

/// Lletra de columna d'Excel: 1 → A, 27 → AA
pub fn columna(mut n: u32) -> String {
    let mut s = String::new();
    while n > 0 {
        s.insert(0, (b'A' + ((n - 1) % 26) as u8) as char);
        n = (n - 1) / 26;
    }
    s
}

fn text(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(*c as u32, 0..=8 | 0x0B | 0x0C | 0x0E..=0x1F))
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Nom de full vàlid i únic: com a màxim 31 caràcters i sense : \ / ? * [ ]
pub fn nom_full(nom: &str, usats: &[String]) -> String {
    let net: String = nom.chars().map(|c| if ":\\/?*[]".contains(c) { ' ' } else { c }).collect();
    let net = net.split_whitespace().collect::<Vec<_>>().join(" ");
    let base: String = if net.is_empty() {
        "Full".into()
    } else {
        net.chars().take(31).collect()
    };
    let mut nom = base.clone();
    let mut i = 2;
    while usats.iter().any(|u| u.to_lowercase() == nom.to_lowercase()) {
        let suf = format!(" ({i})");
        nom = base.chars().take(31 - suf.len()).collect::<String>() + &suf;
        i += 1;
    }
    nom
}

#[derive(Debug, Clone)]
pub enum Valor {
    Buit,
    Text(String),
    Num(f64),
    /// Fórmula i, si en té, el resultat inicial (text o número)
    Formula(String, Option<String>, bool),
}

#[derive(Debug, Clone, Default)]
pub struct FullXlsx {
    pub nom: String,
    /// [fila][columna] → (valor, estil)
    pub celles: BTreeMap<u32, BTreeMap<u32, (Valor, u32)>>,
    pub amplades: BTreeMap<u32, f64>,
    pub altures: BTreeMap<u32, f64>,
    pub combinades: Vec<String>,
    /// rang, valors, títol, error, missatge d'entrada
    pub llistes: Vec<(String, Vec<String>, String, String, String)>,
    pub condicional: Vec<(String, String, u32)>,
    pub fixa: Option<(u32, u32)>,
    pub titols: Option<(u32, u32)>,
    pub horitzontal: bool,
    pub peu: String,
}

impl FullXlsx {
    pub fn posa(&mut self, fila: u32, col: u32, v: Valor, estil: u32) {
        self.celles.entry(fila).or_default().insert(col, (v, estil));
    }
}

/// Estils: 0 normal, 1 títol, 2 subtítol, 3 capçalera, 4 nom, 5 número centrat, 6 data per omplir,
/// 7 casella per a marcar, 8 etiqueta del total, 9 número del total, 10 percentatge, 11 etiqueta «Data»
fn estils() -> String {
    let vora = r#"<left style="thin"><color rgb="FF9AA5B5"/></left><right style="thin"><color rgb="FF9AA5B5"/></right><top style="thin"><color rgb="FF9AA5B5"/></top><bottom style="thin"><color rgb="FF9AA5B5"/></bottom><diagonal/>"#;
    let xf = |font: u32, fill: u32, border: u32, num: u32, align: &str| {
        let mut s = format!(r#"<xf numFmtId="{num}" fontId="{font}" fillId="{fill}" borderId="{border}" xfId="0""#);
        if num > 0 {
            s += r#" applyNumberFormat="1""#;
        }
        if font > 0 {
            s += r#" applyFont="1""#;
        }
        if fill > 0 {
            s += r#" applyFill="1""#;
        }
        if border > 0 {
            s += r#" applyBorder="1""#;
        }
        if align.is_empty() {
            s + "/>"
        } else {
            s + &format!(r#" applyAlignment="1"><alignment {align}/></xf>"#)
        }
    };
    let centre = r#"horizontal="center" vertical="center""#;
    let mut s = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><numFmts count="1"><numFmt numFmtId="164" formatCode="dd/mm"/></numFmts><fonts count="5"><font><sz val="11"/><name val="Calibri"/><family val="2"/></font><font><b/><sz val="15"/><color rgb="FF14284B"/><name val="Calibri"/><family val="2"/></font><font><i/><sz val="10"/><color rgb="FF56607A"/><name val="Calibri"/><family val="2"/></font><font><b/><sz val="10"/><name val="Calibri"/><family val="2"/></font><font><b/><sz val="12"/><color rgb="FF1E7D4F"/><name val="Calibri"/><family val="2"/></font></fonts><fills count="5"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FFE8EDF5"/><bgColor indexed="64"/></patternFill></fill><fill><patternFill patternType="solid"><fgColor rgb="FFFFF6D6"/><bgColor indexed="64"/></patternFill></fill><fill><patternFill patternType="solid"><fgColor rgb="FFF5F7FB"/><bgColor indexed="64"/></patternFill></fill></fills><borders count="2"><border><left/><right/><top/><bottom/><diagonal/></border><border>"#,
    );
    s += vora;
    s += r#"</border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="12">"#;
    s += &xf(0, 0, 0, 0, "");
    s += &xf(1, 0, 0, 0, r#"vertical="center""#);
    s += &xf(2, 0, 0, 0, r#"vertical="center""#);
    s += &xf(3, 2, 1, 0, &format!(r#"{centre} wrapText="1""#));
    s += &xf(0, 0, 1, 0, r#"horizontal="left" vertical="center" indent="1""#);
    s += &xf(0, 0, 1, 0, centre);
    s += &xf(3, 3, 1, 164, centre);
    s += &xf(4, 0, 1, 0, centre);
    s += &xf(3, 4, 1, 0, r#"horizontal="right" vertical="center" indent="1""#);
    s += &xf(3, 4, 1, 0, centre);
    s += &xf(0, 0, 1, 9, centre);
    s += &xf(3, 3, 1, 0, r#"horizontal="right" vertical="center" indent="1""#);
    s += r#"</cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles><dxfs count="1"><dxf><font><b/><color rgb="FF1E7D4F"/></font><fill><patternFill><bgColor rgb="FFDDF3E6"/></patternFill></fill></dxf></dxfs></styleSheet>"#;
    s
}

fn full_xml(f: &FullXlsx) -> String {
    let (mut files, mut max_col, mut max_fila) = (String::new(), 1, 1);
    for (fila, cols) in &f.celles {
        let alt = f
            .altures
            .get(fila)
            .map(|a| format!(r#" ht="{a}" customHeight="1""#))
            .unwrap_or_default();
        files += &format!(r#"<row r="{fila}"{alt}>"#);
        for (col, (v, estil)) in cols {
            let r = format!("{}{fila}", columna(*col));
            files += &match v {
                Valor::Formula(fo, res, es_text) => {
                    let t = if *es_text { r#" t="str""# } else { "" };
                    let v = res.as_ref().map(|x| format!("<v>{}</v>", text(x))).unwrap_or_default();
                    format!(r#"<c r="{r}" s="{estil}"{t}><f>{}</f>{v}</c>"#, text(fo.trim_start_matches('=')))
                }
                Valor::Buit => format!(r#"<c r="{r}" s="{estil}"/>"#),
                Valor::Text(s) if s.is_empty() => format!(r#"<c r="{r}" s="{estil}"/>"#),
                Valor::Num(n) => format!(r#"<c r="{r}" s="{estil}"><v>{n}</v></c>"#),
                Valor::Text(s) => format!(
                    r#"<c r="{r}" s="{estil}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,
                    text(s)
                ),
            };
            max_col = max_col.max(*col);
        }
        files += "</row>";
        max_fila = max_fila.max(*fila);
    }
    let mut x = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheetPr><pageSetUpPr fitToPage="1"/></sheetPr><dimension ref="A1:{}{max_fila}"/>"#,
        columna(max_col)
    );
    match f.fixa {
        Some((c, r)) => {
            let cel = format!("{}{r}", columna(c));
            x += &format!(
                r#"<sheetViews><sheetView workbookViewId="0" zoomScale="110"><pane xSplit="{}" ySplit="{}" topLeftCell="{cel}" activePane="bottomRight" state="frozen"/><selection pane="bottomRight" activeCell="{cel}" sqref="{cel}"/></sheetView></sheetViews>"#,
                c - 1,
                r - 1
            );
        }
        None => x += r#"<sheetViews><sheetView workbookViewId="0"/></sheetViews>"#,
    }
    x += r#"<sheetFormatPr defaultRowHeight="15"/>"#;
    if !f.amplades.is_empty() {
        x += "<cols>";
        for (c, a) in &f.amplades {
            x += &format!(r#"<col min="{c}" max="{c}" width="{a}" customWidth="1"/>"#);
        }
        x += "</cols>";
    }
    x += &format!("<sheetData>{files}</sheetData>");
    if !f.combinades.is_empty() {
        x += &format!(r#"<mergeCells count="{}">"#, f.combinades.len());
        for r in &f.combinades {
            x += &format!(r#"<mergeCell ref="{r}"/>"#);
        }
        x += "</mergeCells>";
    }
    for (i, (rang, t, dxf)) in f.condicional.iter().enumerate() {
        let primera = rang.split(':').next().unwrap_or(rang);
        x += &format!(
            r#"<conditionalFormatting sqref="{rang}"><cfRule type="containsText" dxfId="{dxf}" priority="{}" operator="containsText" text="{}"><formula>NOT(ISERROR(SEARCH("{}",{primera})))</formula></cfRule></conditionalFormatting>"#,
            i + 1,
            text(t),
            text(t)
        );
    }
    if !f.llistes.is_empty() {
        x += &format!(r#"<dataValidations count="{}">"#, f.llistes.len());
        for (rang, valors, titol, error, entrada) in &f.llistes {
            x += &format!(
                r#"<dataValidation type="list" allowBlank="1" showInputMessage="1" showErrorMessage="1" errorTitle="{}" error="{}" promptTitle="{}" prompt="{}" sqref="{rang}"><formula1>"{}"</formula1></dataValidation>"#,
                text(titol),
                text(error),
                text(titol),
                text(entrada),
                text(&valors.join(","))
            );
        }
        x += "</dataValidations>";
    }
    x += &format!(
        r#"<printOptions horizontalCentered="1"/><pageMargins left="0.4" right="0.4" top="0.5" bottom="0.6" header="0.3" footer="0.3"/><pageSetup paperSize="9" orientation="{}" fitToWidth="1" fitToHeight="0"/><headerFooter><oddFooter>{}</oddFooter></headerFooter></worksheet>"#,
        if f.horitzontal { "landscape" } else { "portrait" },
        text(&format!("&L{}&R&P / &N", f.peu.replace('&', "&&")))
    );
    x
}

/// Un llibre d'Excel amb els fulls donats
pub fn llibre(fulls: &[FullXlsx], titol: &str) -> Vec<u8> {
    let (mut tipus, mut relacions, mut llista, mut noms) = (String::new(), String::new(), String::new(), String::new());
    let mut fitxers_fulls = vec![];
    for (i, f) in fulls.iter().enumerate() {
        let n = i + 1;
        fitxers_fulls.push((format!("xl/worksheets/sheet{n}.xml"), full_xml(f).into_bytes()));
        tipus += &format!(
            r#"<Override PartName="/xl/worksheets/sheet{n}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>"#
        );
        relacions += &format!(
            r#"<Relationship Id="rId{n}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet{n}.xml"/>"#
        );
        llista += &format!(r#"<sheet name="{}" sheetId="{n}" r:id="rId{n}"/>"#, text(&f.nom));
        if let Some((a, b)) = f.titols {
            noms += &format!(
                r#"<definedName name="_xlnm.Print_Titles" localSheetId="{i}">'{}'!${a}:${b}</definedName>"#,
                text(&f.nom.replace('\'', "''"))
            );
        }
    }
    let n = fulls.len();
    let defs = if noms.is_empty() {
        String::new()
    } else {
        format!("<definedNames>{noms}</definedNames>")
    };
    let cap = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
    let mut fitxers: Vec<(String, Vec<u8>)> = vec![
        (
            "[Content_Types].xml".into(),
            format!(r#"{cap}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>{tipus}<Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/></Types>"#).into_bytes(),
        ),
        (
            "_rels/.rels".into(),
            format!(r#"{cap}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/></Relationships>"#).into_bytes(),
        ),
        (
            "docProps/core.xml".into(),
            format!(
                r#"{cap}<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dc:title>{}</dc:title><dc:creator>Compàs</dc:creator><dcterms:created xsi:type="dcterms:W3CDTF">{}</dcterms:created></cp:coreProperties>"#,
                text(titol),
                Utc::now().format("%Y-%m-%dT%H:%M:%SZ")
            )
            .into_bytes(),
        ),
        (
            "docProps/app.xml".into(),
            format!(r#"{cap}<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application>Compàs</Application></Properties>"#).into_bytes(),
        ),
        (
            "xl/workbook.xml".into(),
            format!(r#"{cap}<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><bookViews><workbookView/></bookViews><sheets>{llista}</sheets>{defs}<calcPr calcId="191029" fullCalcOnLoad="1"/></workbook>"#).into_bytes(),
        ),
        (
            "xl/_rels/workbook.xml.rels".into(),
            format!(r#"{cap}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{relacions}<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#, n + 1).into_bytes(),
        ),
        ("xl/styles.xml".into(), estils().into_bytes()),
    ];
    fitxers.extend(fitxers_fulls);
    zip_crea(&fitxers)
}

pub const ASSISTENCIA_COLUMNES: u32 = 20;
const FILES_BUIDES: usize = 3;

impl Compas {
    /// Els fulls d'assistència en Excel: d'una agrupació o de totes les que estan d'alta. Retorna (nom del fitxer, contingut)
    pub fn assistencia(&mut self, agrupacio: Option<i64>, columnes: Option<u32>) -> Result<(String, Vec<u8>)> {
        self.requereix("agrupacions.view")?;
        self.requereix("dades.exporta")?;
        let columnes = columnes.filter(|c| (4..=40).contains(c)).unwrap_or(ASSISTENCIA_COLUMNES);
        let agrupacions = match agrupacio {
            Some(id) => self.consulta("SELECT * FROM agrupacions WHERE id = ?", [id])?,
            None => self.consulta("SELECT * FROM agrupacions WHERE estat = 'actiu' ORDER BY nom COLLATE ALFA", [])?,
        };
        if agrupacions.is_empty() {
            return Err(Error::validacio(None, self.t("assist.sense")));
        }
        let mut fulls: Vec<FullXlsx> = vec![];
        for a in &agrupacions {
            let membres = self.consulta(
                "SELECT p.nom, p.cognoms, t.instrument_veu, t.funcio FROM membres t JOIN persones p ON p.id = t.persona_id \
                 WHERE t.agrupacio_id = ? AND t.estat = 'actiu' AND (t.data_baixa IS NULL OR t.data_baixa > date('now','localtime')) \
                 ORDER BY (COALESCE(t.instrument_veu, '') = ''), t.instrument_veu COLLATE ALFA, p.cognoms COLLATE ALFA, p.nom COLLATE ALFA",
                [a.i("id").unwrap_or(0)],
            )?;
            let usats: Vec<String> = fulls.iter().map(|f| f.nom.clone()).collect();
            let f = self.full_assistencia(&a.txt("nom"), &membres, columnes, &usats);
            fulls.push(f);
        }
        let nom = if agrupacio.is_some() {
            agrupacions[0].txt("nom")
        } else {
            self.t("ent.agrupacions")
        };
        let s = crate::informes::slug(&nom);
        let fitxer = format!("assistencia-{}.xlsx", if s.is_empty() { "agrupacions".into() } else { s });
        let x = llibre(&fulls, &format!("{} · {nom}", self.t("assist.titol")));
        self.audita("assistencia", Some("agrupacions"), agrupacio, Some(&nom))?;
        Ok((fitxer, x))
    }

    fn full_assistencia(&self, agrupacio: &str, membres: &[crate::entitats::Valors], columnes: u32, usats: &[String]) -> FullXlsx {
        let primera = 4;
        let ultima = primera + columnes - 1;
        let (col_total, col_pct) = (ultima + 1, ultima + 2);
        let l = columna;
        let rang_dates = format!("${}$4:${}$4", l(primera), l(ultima));
        let fila_ini = 6u32;
        let n_files = membres.len() + FILES_BUIDES;
        let fila_fi = fila_ini + n_files as u32 - 1;
        let fila_total = fila_fi + 1;
        let mut f = FullXlsx {
            nom: nom_full(agrupacio, usats),
            ..Default::default()
        };
        let tx = |s: String| Valor::Text(s);
        f.posa(1, 1, tx(format!("{} · {agrupacio}", self.t("assist.titol"))), 1);
        let sub: Vec<String> = [
            self.cfg("societat_nom"),
            Some(self.tf("assist.exercici", &[&self.nom_exercici(self.any_exercici())])),
            Some(self.t("assist.instruccions")),
        ]
        .into_iter()
        .flatten()
        .collect();
        f.posa(2, 1, tx(sub.join(" · ")), 2);
        f.posa(4, 1, tx(self.t("assist.data")), 11);
        f.posa(4, 2, Valor::Buit, 11);
        f.posa(4, 3, Valor::Buit, 11);
        f.posa(5, 1, tx(self.t("assist.num")), 3);
        f.posa(5, 2, tx(self.t("ent1.membres")), 3);
        f.posa(5, 3, tx(self.t("camp.instrument_veu")), 3);
        for c in primera..=ultima {
            f.posa(4, c, Valor::Buit, 6);
            f.posa(5, c, Valor::Num((c - primera + 1) as f64), 3);
        }
        f.posa(4, col_total, tx(self.t("assist.total")), 3);
        f.posa(4, col_pct, tx("%".into()), 3);
        f.posa(5, col_total, Valor::Buit, 3);
        f.posa(5, col_pct, Valor::Buit, 3);
        for i in 0..n_files {
            let fila = fila_ini + i as u32;
            let m = membres.get(i);
            f.posa(fila, 1, m.map(|_| Valor::Num((i + 1) as f64)).unwrap_or(Valor::Buit), 5);
            f.posa(fila, 2, m.map(|m| tx(nom_llista(m))).unwrap_or(Valor::Buit), 4);
            let inst = m.map(|m| {
                m.s("instrument_veu")
                    .or_else(|| m.s("funcio").filter(|x| x != "membre").map(|x| self.t(&format!("opt.{x}"))))
                    .unwrap_or_default()
            });
            f.posa(fila, 3, inst.map(tx).unwrap_or(Valor::Buit), 4);
            for c in primera..=ultima {
                f.posa(fila, c, Valor::Buit, 7);
            }
            let rang = format!("{}{fila}:{}{fila}", l(primera), l(ultima));
            f.posa(
                fila,
                col_total,
                Valor::Formula(
                    format!("IF($B{fila}=\"\",\"\",COUNTIF({rang},\"X\"))"),
                    Some(if m.is_some() { "0".into() } else { String::new() }),
                    m.is_none(),
                ),
                9,
            );
            f.posa(
                fila,
                col_pct,
                Valor::Formula(
                    format!(
                        "IF(OR($B{fila}=\"\",COUNTA({rang_dates})=0),\"\",{}{fila}/COUNTA({rang_dates}))",
                        l(col_total)
                    ),
                    Some(String::new()),
                    true,
                ),
                10,
            );
        }
        f.posa(fila_total, 1, tx(self.t("assist.assistents")), 8);
        f.posa(fila_total, 2, Valor::Buit, 8);
        f.posa(fila_total, 3, Valor::Buit, 8);
        for c in primera..=ultima {
            let lc = l(c);
            f.posa(
                fila_total,
                c,
                Valor::Formula(
                    format!("IF({lc}$4=\"\",\"\",COUNTIF({lc}{fila_ini}:{lc}{fila_fi},\"X\"))"),
                    Some(String::new()),
                    true,
                ),
                9,
            );
        }
        f.posa(fila_total, col_total, Valor::Buit, 8);
        f.posa(fila_total, col_pct, Valor::Buit, 8);
        f.amplades
            .extend([(1, 5.0), (2, 30.0), (3, 16.0), (col_total, 7.0), (col_pct, 7.0)]);
        for c in primera..=ultima {
            f.amplades.insert(c, 6.5);
        }
        f.altures.extend([(1, 24.0), (4, 22.0), (5, 20.0)]);
        for fila in fila_ini..=fila_total {
            f.altures.insert(fila, 19.0);
        }
        let caselles = format!("{}{fila_ini}:{}{fila_fi}", l(primera), l(ultima));
        f.combinades = vec![
            format!("A1:{}1", l(col_pct)),
            format!("A2:{}2", l(col_pct)),
            "A4:C4".into(),
            format!("A{fila_total}:C{fila_total}"),
            format!("{}4:{}5", l(col_total), l(col_total)),
            format!("{}4:{}5", l(col_pct), l(col_pct)),
        ];
        f.llistes = vec![(
            caselles.clone(),
            vec!["X".into()],
            self.t("assist.titol"),
            self.t("assist.error"),
            self.t("assist.entrada"),
        )];
        f.condicional = vec![(caselles, "X".into(), 0)];
        f.fixa = Some((primera, fila_ini));
        f.titols = Some((4, 5));
        f.horitzontal = true;
        f.peu = format!("{} · {agrupacio}", self.cfg("societat_nom").unwrap_or_else(|| "Compàs".into()));
        f
    }
}
