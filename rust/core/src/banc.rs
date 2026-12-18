// Fitxers del banc: l'extracte del compte (Norma 43 o camt.053) i els avisos de rebuts retornats
// (camt.054 o pain.002). Tot es llig ací, sense connectar amb el banc: la persona baixa el fitxer
// de la web del banc i l'obri amb Compàs.
//  - Quadrar el compte: cada moviment del banc es busca en el llibre de caixa (mateix import, data pròxima).
//    Els que no hi són es poden afegir; els que només són a Compàs es mostren a banda.
//  - Rebuts retornats: els rebuts domiciliats porten «R<id>-<número>» com a referència (EndToEndId);
//    si el banc el retorna, Compàs el reconeix i el pot marcar com a retornat amb el motiu.
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::caixa::MovimentCaixa;
use crate::economia::{iban_amagat, id_sepa, round2};
use crate::entitats::NOM_PERSONA_SQL;
use crate::{Compas, Error, Result};
use quick_xml::events::Event;
use quick_xml::Reader;
use regex::Regex;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::LazyLock;

/// Dies de diferència que es permeten entre la data del banc i la de Compàs
const MARGE_DIES: i64 = 7;

#[derive(Debug, Clone, Serialize)]
pub struct LiniaBanc {
    pub data: String,
    pub concepte: String,
    /// Positiu: entra diners; negatiu: n'ixen
    pub import: f64,
    /// «quadra» (ja és a Compàs), «falta» (no hi és) o «devolucio» (un rebut retornat)
    pub estat: String,
    /// El moviment de Compàs amb què quadra: (on es mira, id) i el seu concepte
    pub compas: Option<(String, i64)>,
    pub compas_concepte: Option<String>,
    /// Si és un rebut retornat: l'id del rebut
    pub rebut: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Devolucio {
    pub rebut: i64,
    pub numero: String,
    pub persona: String,
    pub import: f64,
    pub data: Option<String>,
    pub motiu: Option<String>,
    /// Estat del rebut ara: si ja està «retornat», no cal fer res
    pub estat: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FitxerBanc {
    /// «n43», «camt053», «camt054» o «pain002»
    pub format: String,
    pub compte: Option<String>,
    pub des: Option<String>,
    pub fins: Option<String>,
    pub saldo_inicial: Option<f64>,
    pub saldo_final: Option<f64>,
    /// El saldo del banc segons Compàs el dia «fins» (si s'ha apuntat el saldo de l'1 de gener)
    pub saldo_compas: Option<f64>,
    pub linies: Vec<LiniaBanc>,
    pub devolucions: Vec<Devolucio>,
    /// Moviments del banc que són a Compàs però no a l'extracte
    pub nomes_compas: Vec<MovimentCaixa>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NouMovimentBanc {
    pub data: String,
    pub concepte: String,
    pub import: f64,
    pub categoria: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MarcaDevolucio {
    pub rebut: i64,
    pub motiu: Option<String>,
    pub data: Option<String>,
}

/// Un moviment tal com el dona el banc
#[derive(Debug, Clone, Default)]
struct MovBanc {
    data: String,
    concepte: String,
    import: f64,
    /// Tot el text del moviment, per a buscar-hi les referències dels rebuts
    text: String,
    /// El banc diu que és una devolució (camt: RtrInf)
    retorn: bool,
    motiu: Option<String>,
    /// Referències de rebuts (EndToEndId) que porta el moviment
    referencies: Vec<String>,
}

#[derive(Debug, Default)]
struct Llegit {
    format: String,
    compte: Option<String>,
    des: Option<String>,
    fins: Option<String>,
    saldo_inicial: Option<f64>,
    saldo_final: Option<f64>,
    moviments: Vec<MovBanc>,
    /// Rebutjos sense moviment (pain.002): (referència, motiu)
    rebutjos: Vec<(String, Option<String>)>,
}

static REF_REBUT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bR(\d{1,9})-([0-9A-Za-z][0-9A-Za-z-]*)").unwrap());
/// Codis de motiu de devolució SEPA que poden aparéixer dins del concepte
static CODI_MOTIU: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(AC0[146]|AC13|AG0[12]|AM0[45]|BE05|CNOR|DNOR|FF01|MD0[1267]|MS0[23]|RC01|RR0[1-4]|SL01)\b").unwrap());
static PARAULES_RETORN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)devol|retorn|rechaz|rebutj|impag|return|reject|r-transac").unwrap());

/* ------------------------------ Lectura ------------------------------ */

/// Bytes → text: UTF-8 o, si no ho és (els fitxers de Norma 43 solen ser Latin-1), Latin-1
fn text(d: &[u8]) -> String {
    let d = d.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(d);
    match std::str::from_utf8(d) {
        Ok(s) => s.to_string(),
        Err(_) => d.iter().map(|&b| b as char).collect(),
    }
}

fn llig(d: &[u8]) -> Option<Llegit> {
    let s = text(d);
    let inici = s.trim_start();
    if inici.starts_with('<') {
        return llig_xml(&s);
    }
    if inici.starts_with("11") {
        return llig_n43(&s);
    }
    None
}

/// 260307 → 2026-03-07
fn data_n43(s: &str) -> Option<String> {
    if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(format!("20{}-{}-{}", &s[0..2], &s[2..4], &s[4..6]))
}

fn import_n43(dh: &str, s: &str, deure: &str) -> Option<f64> {
    let n: f64 = s.trim().parse::<u64>().ok()? as f64 / 100.0;
    Some(if dh == deure { -n } else { n })
}

/// Norma 43 (AEB, quadern 43): línies de 80 caràcters. 11 capçalera del compte, 22 moviment, 23 concepte, 33 final del compte
fn llig_n43(s: &str) -> Option<Llegit> {
    let mut l = Llegit {
        format: "n43".into(),
        ..Default::default()
    };
    let mut actual: Option<MovBanc> = None;
    let mut algun = false;
    let tros = |x: &str, a: usize, b: usize| x.chars().skip(a).take(b - a).collect::<String>();
    for linia in s.lines() {
        let linia = linia.trim_end_matches(['\r', '\n']);
        if linia.len() < 20 {
            continue;
        }
        match &linia[..2] {
            "11" => {
                algun = true;
                l.compte = Some(format!("{} {} {}", tros(linia, 2, 6), tros(linia, 6, 10), tros(linia, 10, 20)));
                l.des = data_n43(&tros(linia, 20, 26));
                l.fins = data_n43(&tros(linia, 26, 32));
                l.saldo_inicial = import_n43(&tros(linia, 32, 33), &tros(linia, 33, 47), "1");
            }
            "22" => {
                if let Some(m) = actual.take() {
                    l.moviments.push(m);
                }
                let import = import_n43(&tros(linia, 27, 28), &tros(linia, 28, 42), "1")?;
                let refs = format!("{} {}", tros(linia, 52, 64).trim(), tros(linia, 64, 80).trim());
                actual = Some(MovBanc {
                    data: data_n43(&tros(linia, 10, 16))?,
                    concepte: String::new(),
                    import,
                    text: refs,
                    ..Default::default()
                });
            }
            "23" => {
                if let Some(m) = actual.as_mut() {
                    let c = format!("{} {}", tros(linia, 4, 42).trim(), tros(linia, 42, 80).trim());
                    let c = c.trim();
                    if !c.is_empty() {
                        if !m.concepte.is_empty() {
                            m.concepte.push(' ');
                        }
                        m.concepte.push_str(c);
                    }
                }
            }
            "33" => {
                if let Some(m) = actual.take() {
                    l.moviments.push(m);
                }
                l.saldo_final = import_n43(&tros(linia, 58, 59), &tros(linia, 59, 73), "1");
            }
            _ => {}
        }
    }
    if let Some(m) = actual.take() {
        l.moviments.push(m);
    }
    if !algun {
        return None;
    }
    for m in l.moviments.iter_mut() {
        m.concepte = m.concepte.split_whitespace().collect::<Vec<_>>().join(" ");
        m.text = format!("{} {}", m.concepte, m.text);
        m.retorn = m.import < 0.0 && PARAULES_RETORN.is_match(&m.text);
        m.referencies = REF_REBUT.find_iter(&m.text).map(|x| x.as_str().to_string()).collect();
        if m.concepte.is_empty() {
            m.concepte = m.text.trim().to_string();
        }
    }
    Some(l)
}

/// Un arbre XML ben senzill: nom (sense espai de noms), text i fills
#[derive(Debug, Default)]
struct Node {
    nom: String,
    text: String,
    fills: Vec<Node>,
}

impl Node {
    fn fill(&self, nom: &str) -> Option<&Node> {
        self.fills.iter().find(|f| f.nom == nom)
    }
    /// «Bal/Amt»
    fn cami(&self, cami: &str) -> Option<&Node> {
        cami.split('/').try_fold(self, |n, p| n.fill(p))
    }
    fn txt(&self, cami: &str) -> Option<String> {
        self.cami(cami).map(|n| n.text.trim().to_string()).filter(|s| !s.is_empty())
    }
    fn tots<'a>(&'a self, nom: &str, v: &mut Vec<&'a Node>) {
        for f in &self.fills {
            if f.nom == nom {
                v.push(f);
            } else {
                f.tots(nom, v);
            }
        }
    }
    fn busca(&self, nom: &str) -> Vec<&Node> {
        let mut v = vec![];
        self.tots(nom, &mut v);
        v
    }
    /// Tot el text de dins, junt
    fn tot_text(&self, s: &mut String) {
        if !self.text.trim().is_empty() {
            s.push_str(self.text.trim());
            s.push(' ');
        }
        for f in &self.fills {
            f.tot_text(s);
        }
    }
}

fn arbre(s: &str) -> Option<Node> {
    let mut r = Reader::from_str(s);
    let mut pila: Vec<Node> = vec![Node::default()];
    loop {
        match r.read_event() {
            Ok(Event::Start(e)) => pila.push(Node {
                nom: e.local_name().as_ref().to_string(),
                ..Default::default()
            }),
            Ok(Event::Empty(e)) => {
                let n = Node {
                    nom: e.local_name().as_ref().to_string(),
                    ..Default::default()
                };
                pila.last_mut()?.fills.push(n);
            }
            Ok(Event::Text(t)) => pila.last_mut()?.text.push_str(&t.xml10_content()),
            Ok(Event::CData(t)) => pila.last_mut()?.text.push_str(t.as_ref()),
            Ok(Event::GeneralRef(x)) => pila.last_mut()?.text.push_str(&crate::fulls::referencia(&x)),
            Ok(Event::End(_)) => {
                let n = pila.pop()?;
                pila.last_mut()?.fills.push(n);
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return None,
        }
    }
    pila.pop()
}

fn import_xml(n: &Node) -> Option<f64> {
    let a: f64 = n.txt("Amt")?.parse().ok()?;
    Some(if n.txt("CdtDbtInd").as_deref() == Some("DBIT") { -a } else { a })
}

fn data_xml(n: Option<&Node>) -> Option<String> {
    let n = n?;
    n.txt("Dt").or_else(|| n.txt("DtTm")).map(|d| d.chars().take(10).collect())
}

fn llig_xml(s: &str) -> Option<Llegit> {
    let doc = arbre(s)?;
    let arrel = doc.fills.first()?;
    let cos = arrel.fills.first()?;
    let mut l = Llegit::default();
    match cos.nom.as_str() {
        // camt.053 (extracte) i camt.054 (avís de moviments): els dos tenen «Ntry»
        "BkToCstmrStmt" | "BkToCstmrDbtCdtNtfctn" | "BkToCstmrAcctRpt" => {
            l.format = if cos.nom == "BkToCstmrDbtCdtNtfctn" { "camt054" } else { "camt053" }.into();
            let blocs: Vec<&Node> = cos
                .fills
                .iter()
                .filter(|f| ["Stmt", "Ntfctn", "Rpt"].contains(&f.nom.as_str()))
                .collect();
            for b in blocs {
                if l.compte.is_none() {
                    l.compte = b.txt("Acct/Id/IBAN").map(|i| iban_amagat(&i));
                }
                if let Some(p) = b.fill("FrToDt") {
                    if l.des.is_none() {
                        l.des = p.txt("FrDtTm").or_else(|| p.txt("FrDt")).map(|d| d.chars().take(10).collect());
                    }
                    if let Some(f) = p.txt("ToDtTm").or_else(|| p.txt("ToDt")) {
                        l.fins = Some(f.chars().take(10).collect());
                    }
                }
                for bal in b.fills.iter().filter(|f| f.nom == "Bal") {
                    let tipus = bal.txt("Tp/CdOrPrtry/Cd").unwrap_or_default();
                    match tipus.as_str() {
                        "OPBD" | "PRCD" if l.saldo_inicial.is_none() => l.saldo_inicial = import_xml(bal),
                        "CLBD" => l.saldo_final = import_xml(bal),
                        _ => {}
                    }
                }
                for n in b.fills.iter().filter(|f| f.nom == "Ntry") {
                    if n.txt("RvslInd").as_deref() == Some("true") {
                        continue;
                    }
                    let Some(import) = import_xml(n) else { continue };
                    let data = data_xml(n.fill("BookgDt"))
                        .or_else(|| data_xml(n.fill("ValDt")))
                        .unwrap_or_default();
                    let txs = n.busca("TxDtls");
                    let mut tot = String::new();
                    n.tot_text(&mut tot);
                    let retorn = txs.iter().any(|t| t.fill("RtrInf").is_some());
                    let motiu = txs.iter().find_map(|t| t.txt("RtrInf/Rsn/Cd"));
                    let mut referencies: Vec<String> = txs.iter().filter_map(|t| t.txt("Refs/EndToEndId")).collect();
                    referencies.extend(REF_REBUT.find_iter(&tot).map(|x| x.as_str().to_string()));
                    referencies.dedup();
                    let concepte = n
                        .txt("AddtlNtryInf")
                        .or_else(|| txs.iter().find_map(|t| t.txt("RmtInf/Ustrd")))
                        .or_else(|| {
                            txs.iter()
                                .find_map(|t| t.txt("RltdPties/Dbtr/Nm").or_else(|| t.txt("RltdPties/Cdtr/Nm")))
                        })
                        .or_else(|| n.txt("BkTxCd/Prtry/Cd"))
                        .unwrap_or_default();
                    l.moviments.push(MovBanc {
                        data,
                        concepte: concepte.split_whitespace().collect::<Vec<_>>().join(" "),
                        import,
                        retorn: retorn || (import < 0.0 && PARAULES_RETORN.is_match(&tot)),
                        motiu,
                        text: tot,
                        referencies,
                    });
                }
            }
        }
        // pain.002: l'estat de cada rebut de la remesa (els rebutjats, «RJCT»)
        "CstmrPmtStsRpt" => {
            l.format = "pain002".into();
            for t in cos.busca("TxInfAndSts") {
                let estat = t.txt("TxSts").unwrap_or_default();
                if !["RJCT", "CANC"].contains(&estat.as_str()) {
                    continue;
                }
                if let Some(r) = t.txt("OrgnlEndToEndId") {
                    l.rebutjos.push((r, t.txt("StsRsnInf/Rsn/Cd")));
                }
            }
            // Si tota la remesa és rebutjada, ho diu en el grup
            if l.rebutjos.is_empty() && cos.txt("OrgnlGrpInfAndSts/GrpSts").as_deref() == Some("RJCT") {
                return Some(l);
            }
        }
        _ => return None,
    }
    Some(l)
}

/* ------------------------------ Compàs ------------------------------ */

fn dies(a: &str, b: &str) -> i64 {
    let p = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
    match (p(a), p(b)) {
        (Some(x), Some(y)) => (x - y).num_days().abs(),
        _ => i64::MAX,
    }
}

impl Compas {
    /// El rebut d'una referència «R<id>-<número>», si és seu de veres (no només un número que s'hi assembla)
    fn rebut_de_referencia(&self, referencia: &str) -> Result<Option<Devolucio>> {
        let Some(c) = REF_REBUT.captures(referencia) else { return Ok(None) };
        let Ok(id) = c[1].parse::<i64>() else { return Ok(None) };
        let fila: Option<(String, String, f64, String, String)> = self
            .conn
            .query_row(
                &format!(
                    "SELECT COALESCE(r.numero, ''), {NOM_PERSONA_SQL}, r.import, r.estat, r.forma_pagament FROM rebuts r \
                     JOIN persones p ON p.id = r.persona_id WHERE r.id = ?"
                ),
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()?;
        let Some((numero, persona, import, estat, forma)) = fila else {
            return Ok(None);
        };
        if forma != "domiciliacio" {
            return Ok(None);
        }
        // La referència que es va posar en la remesa; el banc la pot tallar, però el principi ha de coincidir
        let esperada = id_sepa(&format!("R{id}-{}", numero.replace('/', "-")), 35);
        let trobada = c.get(0).map(|m| m.as_str()).unwrap_or("");
        let n = trobada.len().min(esperada.len());
        if n < 4 || esperada[..n] != trobada[..n] {
            return Ok(None);
        }
        Ok(Some(Devolucio {
            rebut: id,
            numero,
            persona,
            import,
            data: None,
            motiu: None,
            estat,
        }))
    }

    /// Els moviments del banc a Compàs entre dues dates (de tots els anys que calga)
    fn moviments_banc(&self, des: &str, fins: &str) -> Result<Vec<MovimentCaixa>> {
        let any = |d: &str| d.get(0..4).and_then(|a| a.parse::<i32>().ok());
        let (Some(a), Some(b)) = (any(des), any(fins)) else {
            return Ok(vec![]);
        };
        let mut v = vec![];
        for a in a..=b.min(a + 5) {
            v.extend(
                self.moviments_any(a)?
                    .into_iter()
                    .filter(|m| m.compte == "banc" && m.data.as_str() >= des && m.data.as_str() <= fins),
            );
        }
        Ok(v)
    }

    /// El saldo del banc segons Compàs al final d'un dia (si s'ha apuntat el saldo de l'1 de gener d'eixe any)
    fn saldo_banc_compas(&self, dia: &str) -> Result<Option<f64>> {
        let Some(any) = dia.get(0..4).and_then(|a| a.parse::<i32>().ok()) else {
            return Ok(None);
        };
        let Some(inicial) = self.config(&format!("caixa_saldo_{any}_banc"))?.and_then(|v| v.parse::<f64>().ok()) else {
            return Ok(None);
        };
        let s: f64 = self
            .moviments_any(any)?
            .iter()
            .filter(|m| m.compte == "banc" && m.data.as_str() <= dia)
            .map(|m| m.import)
            .sum();
        Ok(Some(round2(inicial + s)))
    }

    /// Obri un fitxer del banc i el compara amb Compàs (no canvia res)
    pub fn llig_fitxer_banc(&self, fitxer: &Path) -> Result<FitxerBanc> {
        self.requereix("economia.view")?;
        let d = std::fs::read(fitxer)?;
        self.analitza_banc(&d)
    }

    pub fn analitza_banc(&self, d: &[u8]) -> Result<FitxerBanc> {
        self.requereix("economia.view")?;
        let Some(l) = llig(d) else {
            return Err(Error::validacio(None, self.t("banc.err_format")));
        };
        let mut devolucions: Vec<Devolucio> = vec![];
        fn afig_dev(dv: Devolucio, devs: &mut Vec<Devolucio>) {
            if !devs.iter().any(|x| x.rebut == dv.rebut) {
                devs.push(dv);
            }
        }
        // Les dates de l'extracte: les que diu el fitxer o, si no, les dels moviments
        let mut dates: Vec<&str> = l.moviments.iter().map(|m| m.data.as_str()).filter(|d| !d.is_empty()).collect();
        dates.sort_unstable();
        let des = l.des.clone().or_else(|| dates.first().map(|d| d.to_string()));
        let fins = l.fins.clone().or_else(|| dates.last().map(|d| d.to_string()));

        // Els moviments de Compàs per a quadrar (amb un marge de dies a cada costat)
        let mut compas: Vec<(MovimentCaixa, Option<f64>, bool)> = vec![];
        if l.format == "n43" || l.format == "camt053" {
            if let (Some(a), Some(b)) = (&des, &fins) {
                let marge = |d: &str, n: i64| {
                    chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d")
                        .map(|x| (x + chrono::Duration::days(n)).format("%Y-%m-%d").to_string())
                        .unwrap_or_else(|_| d.to_string())
                };
                for m in self.moviments_banc(&marge(a, -MARGE_DIES), &marge(b, MARGE_DIES))? {
                    // Una remesa la paga el banc sencera, encara que després es retornen rebuts:
                    // també es busca pel total de tots els rebuts que portava
                    let brut = if m.enllac.0 == "remesa" {
                        self.conn
                            .query_row(
                                "SELECT SUM(import) FROM rebuts WHERE remesa_id = ? AND estat IN ('pagat', 'retornat')",
                                [m.enllac.1],
                                |r| r.get::<_, Option<f64>>(0),
                            )?
                            .map(round2)
                    } else {
                        None
                    };
                    compas.push((m, brut, false));
                }
            }
        }

        let mut linies = vec![];
        for m in &l.moviments {
            // Rebuts retornats que porta este moviment
            let mut rebut = None;
            if m.retorn || m.import < 0.0 {
                let motiu = m.motiu.clone().or_else(|| CODI_MOTIU.find(&m.text).map(|x| x.as_str().to_string()));
                for r in &m.referencies {
                    if let Some(mut dv) = self.rebut_de_referencia(r)? {
                        dv.data = Some(m.data.clone()).filter(|d| !d.is_empty());
                        dv.motiu = motiu.clone();
                        rebut.get_or_insert(dv.rebut);
                        afig_dev(dv, &mut devolucions);
                    }
                }
            }
            let mut linia = LiniaBanc {
                data: m.data.clone(),
                concepte: m.concepte.clone(),
                import: round2(m.import),
                estat: "falta".into(),
                compas: None,
                compas_concepte: None,
                rebut,
            };
            if rebut.is_some() && m.import < 0.0 {
                linia.estat = "devolucio".into();
            } else {
                // El moviment de Compàs amb el mateix import i la data més pròxima
                let millor = compas
                    .iter()
                    .enumerate()
                    .filter(|(_, (c, brut, usat))| {
                        !usat && ((c.import - m.import).abs() < 0.005 || brut.is_some_and(|b| (b - m.import).abs() < 0.005))
                    })
                    .map(|(i, (c, _, _))| (i, dies(&c.data, &m.data)))
                    .filter(|(_, d)| *d <= MARGE_DIES)
                    .min_by_key(|(_, d)| *d);
                if let Some((i, _)) = millor {
                    compas[i].2 = true;
                    linia.estat = "quadra".into();
                    linia.compas = Some(compas[i].0.enllac.clone());
                    linia.compas_concepte = Some(compas[i].0.concepte.clone());
                }
            }
            linies.push(linia);
        }
        for (r, motiu) in &l.rebutjos {
            if let Some(mut dv) = self.rebut_de_referencia(r)? {
                dv.motiu = motiu.clone();
                afig_dev(dv, &mut devolucions);
            }
        }
        let nomes_compas = match (&des, &fins) {
            (Some(a), Some(b)) => compas
                .into_iter()
                .filter(|(c, _, usat)| !usat && c.data.as_str() >= a.as_str() && c.data.as_str() <= b.as_str())
                .map(|(c, _, _)| c)
                .collect(),
            _ => vec![],
        };
        let saldo_compas = match (&fins, l.format.as_str()) {
            (Some(f), "n43" | "camt053") => self.saldo_banc_compas(f)?,
            _ => None,
        };
        Ok(FitxerBanc {
            format: l.format,
            compte: l.compte,
            des,
            fins,
            saldo_inicial: l.saldo_inicial.map(round2),
            saldo_final: l.saldo_final.map(round2),
            saldo_compas,
            linies,
            devolucions,
            nomes_compas,
        })
    }

    /// Marca com a retornats els rebuts que el banc ha tornat (amb el motiu, si el banc el diu)
    pub fn marca_devolucions(&mut self, llista: &[MarcaDevolucio]) -> Result<usize> {
        self.requereix("economia.edit")?;
        let mut n = 0;
        for d in llista {
            let estat: Option<(String, String)> = self
                .conn
                .query_row("SELECT estat, forma_pagament FROM rebuts WHERE id = ?", [d.rebut], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })
                .optional()?;
            let Some((estat, forma)) = estat else { continue };
            if forma != "domiciliacio" || !["pagat", "per_cobrar"].contains(&estat.as_str()) {
                continue;
            }
            self.accio_rebut(d.rebut, "retornat", None, None)?;
            let motiu = d.motiu.as_deref().filter(|m| !m.is_empty()).map(|m| self.motiu_retorn(m));
            let data = d
                .data
                .as_deref()
                .filter(|x| crate::data_valida(x))
                .map(crate::economia::data_llegible);
            if motiu.is_some() || data.is_some() {
                let nota = self.tf(
                    "banc.nota_retorn",
                    &[
                        &data.map(|d| self.tf("banc.el_dia", &[&d])).unwrap_or_default(),
                        &motiu.unwrap_or_else(|| self.t("banc.motiu_desconegut")),
                    ],
                );
                self.conn.execute(
                    "UPDATE rebuts SET observacions = trim(COALESCE(observacions, '') || char(10) || ?) WHERE id = ?",
                    params![nota, d.rebut],
                )?;
            }
            n += 1;
        }
        Ok(n)
    }

    /// «AM04» → «AM04: sense fons»
    pub fn motiu_retorn(&self, codi: &str) -> String {
        let clau = format!("banc.motiu.{codi}");
        let t = self.t(&clau);
        if t == clau {
            codi.to_string()
        } else {
            format!("{codi}: {t}")
        }
    }

    /// Apunta al llibre de caixa (compte del banc) els moviments de l'extracte que encara no hi eren
    pub fn afig_moviments_banc(&mut self, llista: &[NouMovimentBanc]) -> Result<usize> {
        self.requereix("economia.edit")?;
        let cats: Vec<String> = self.categories_caixa()?.into_iter().map(|(c, _)| c).collect();
        for m in llista {
            if !crate::data_valida(&m.data) || !m.import.is_finite() || m.import == 0.0 {
                return Err(Error::validacio(None, self.t("err.import")));
            }
            if !cats.contains(&m.categoria) {
                return Err(Error::validacio(None, self.tf("err.obligatori", &[&self.t("camp.categoria")])));
            }
        }
        let tx = self.conn.unchecked_transaction()?;
        for m in llista {
            let concepte: String = m.concepte.trim().chars().take(200).collect();
            let concepte = if concepte.is_empty() { self.t("banc.moviment") } else { concepte };
            tx.execute(
                "INSERT INTO moviments(data, tipus, compte, categoria, concepte, import, observacions) VALUES (?, ?, 'banc', ?, ?, ?, ?)",
                params![
                    m.data,
                    if m.import > 0.0 { "ingres" } else { "despesa" },
                    m.categoria,
                    concepte,
                    round2(m.import.abs()),
                    self.t("banc.obs_extracte")
                ],
            )?;
        }
        tx.commit()?;
        self.audita(
            "crea",
            Some("moviments"),
            None,
            Some(&self.tf("banc.audit_afegits", &[&llista.len().to_string()])),
        )?;
        Ok(llista.len())
    }
}

#[cfg(test)]
mod proves {
    use super::*;

    #[test]
    fn norma_43() {
        let mut s = String::new();
        let lin = |x: String| format!("{x:<80}\n");
        s += &lin(format!(
            "11{}{}{}{}{}{}{:014}{}",
            "2100", "1234", "0200123456", "260301", "260331", "2", 150000, "978"
        ));
        s += &lin(format!(
            "22{}{}{}{}{}{}{}{:014}{:010}{:<12}{:<16}",
            "    ", "1234", "260305", "260305", "03", "000", "2", 12345, 0, "", "REMESA"
        ));
        s += &lin(format!("23{}{:<38}{:<38}", "01", "ABONO REMESA RECIBOS", ""));
        s += &lin(format!(
            "22{}{}{}{}{}{}{}{:014}{:010}{:<12}{:<16}",
            "    ", "1234", "260310", "260310", "03", "000", "1", 2500, 0, "", ""
        ));
        s += &lin(format!("23{}{:<38}{:<38}", "01", "DEVOLUCION RECIBO R42-2026-0007", "AM04"));
        s += &lin(format!(
            "33{}{}{}{:05}{:014}{:05}{:014}{}{:014}{}",
            "2100", "1234", "0200123456", 1, 2500, 1, 12345, "2", 159845, "978"
        ));
        let l = llig(s.as_bytes()).unwrap();
        assert_eq!(l.format, "n43");
        assert_eq!(l.des.as_deref(), Some("2026-03-01"));
        assert_eq!(l.saldo_inicial, Some(1500.0));
        assert_eq!(l.saldo_final, Some(1598.45));
        assert_eq!(l.moviments.len(), 2);
        assert_eq!(l.moviments[0].import, 123.45);
        assert_eq!(l.moviments[0].concepte, "ABONO REMESA RECIBOS");
        assert_eq!(l.moviments[1].import, -25.0);
        assert!(l.moviments[1].retorn);
        assert_eq!(l.moviments[1].referencies, vec!["R42-2026-0007".to_string()]);
    }

    #[test]
    fn camt_053_i_pain_002() {
        let x = r#"<?xml version="1.0"?><Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.02"><BkToCstmrStmt><GrpHdr/>
<Stmt><Acct><Id><IBAN>ES9121000418450200051332</IBAN></Id></Acct>
<Bal><Tp><CdOrPrtry><Cd>OPBD</Cd></CdOrPrtry></Tp><Amt Ccy="EUR">100.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2026-03-01</Dt></Dt></Bal>
<Bal><Tp><CdOrPrtry><Cd>CLBD</Cd></CdOrPrtry></Tp><Amt Ccy="EUR">80.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2026-03-31</Dt></Dt></Bal>
<Ntry><Amt Ccy="EUR">20.00</Amt><CdtDbtInd>DBIT</CdtDbtInd><BookgDt><Dt>2026-03-12</Dt></BookgDt>
<NtryDtls><TxDtls><Refs><EndToEndId>R7-2026-0001</EndToEndId></Refs><RtrInf><Rsn><Cd>MD06</Cd></Rsn></RtrInf></TxDtls></NtryDtls>
<AddtlNtryInf>DEVOLUCION RECIBO</AddtlNtryInf></Ntry></Stmt></BkToCstmrStmt></Document>"#;
        let l = llig(x.as_bytes()).unwrap();
        assert_eq!(l.format, "camt053");
        assert_eq!(l.saldo_inicial, Some(100.0));
        assert_eq!(l.saldo_final, Some(80.0));
        assert_eq!(l.moviments[0].import, -20.0);
        assert!(l.moviments[0].retorn);
        assert_eq!(l.moviments[0].motiu.as_deref(), Some("MD06"));
        assert_eq!(l.moviments[0].referencies[0], "R7-2026-0001");

        let p = r#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.002.001.03"><CstmrPmtStsRpt><GrpHdr/>
<OrgnlGrpInfAndSts><OrgnlMsgId>X</OrgnlMsgId></OrgnlGrpInfAndSts><OrgnlPmtInfAndSts>
<TxInfAndSts><OrgnlEndToEndId>R8-2026-0002</OrgnlEndToEndId><TxSts>RJCT</TxSts><StsRsnInf><Rsn><Cd>AC04</Cd></Rsn></StsRsnInf></TxInfAndSts>
<TxInfAndSts><OrgnlEndToEndId>R9-2026-0003</OrgnlEndToEndId><TxSts>ACCP</TxSts></TxInfAndSts>
</OrgnlPmtInfAndSts></CstmrPmtStsRpt></Document>"#;
        let l = llig(p.as_bytes()).unwrap();
        assert_eq!(l.format, "pain002");
        assert_eq!(l.rebutjos, vec![("R8-2026-0002".to_string(), Some("AC04".to_string()))]);
    }
}
