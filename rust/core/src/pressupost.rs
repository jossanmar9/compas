// Pressupost de l'any: el que es preveu ingressar i gastar en cada categoria del llibre de caixa,
// al costat del que de veres s'ha ingressat i gastat (el mateix que suma el llibre de caixa).
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::economia::round2;
use crate::{Compas, Error, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize)]
pub struct LiniaPressupost {
    pub categoria: String,
    pub nom: String,
    /// «ingres» o «despesa»
    pub tipus: String,
    pub previst: f64,
    pub real: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Pressupost {
    pub any: i32,
    pub anys: Vec<i32>,
    /// Si encara no s'ha apuntat cap import previst per a l'any
    pub buit: bool,
    pub ingressos: Vec<LiniaPressupost>,
    pub despeses: Vec<LiniaPressupost>,
    pub previst_ingressos: f64,
    pub previst_despeses: f64,
    pub real_ingressos: f64,
    pub real_despeses: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPressupost {
    pub categoria: String,
    pub tipus: String,
    pub import: f64,
}

impl Compas {
    /// Les categories del llibre de caixa (codi, nom), per a triar-ne una
    pub fn categories_caixa_visibles(&self) -> Result<Vec<(String, String)>> {
        self.requereix("economia.view")?;
        self.categories_caixa()
    }

    /// Ingressos i despeses de veres de l'any, per categoria (codi → (ingressos, despeses))
    pub(crate) fn real_per_categoria(&self, any: i32) -> Result<HashMap<String, (f64, f64)>> {
        let mut r: HashMap<String, (f64, f64)> = HashMap::new();
        for m in self.moviments_any(any)? {
            let e = r.entry(m.categoria).or_default();
            if m.import > 0.0 {
                e.0 += m.import;
            } else {
                e.1 -= m.import;
            }
        }
        Ok(r)
    }

    pub fn pressupost(&self, any: Option<i32>) -> Result<Pressupost> {
        self.requereix("economia.view")?;
        let hui = chrono::Datelike::year(&chrono::Local::now().date_naive());
        let any = any.unwrap_or(hui);
        let mut previst: HashMap<(String, String), f64> = HashMap::new();
        let mut st = self
            .conn
            .prepare("SELECT categoria, tipus, import FROM pressupostos WHERE exercici = ?")?;
        for x in st.query_map([any], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, f64>(2)?)))? {
            let (c, t, i) = x?;
            previst.insert((c, t), i);
        }
        let real = self.real_per_categoria(any)?;
        let cats = self.categories_caixa()?;
        // Les categories de l'entitat, en el seu ordre, i al final les que només apareixen en moviments vells
        let mut codis: Vec<(String, String)> = cats.clone();
        for c in real.keys().chain(previst.keys().map(|(c, _)| c)) {
            if !codis.iter().any(|(x, _)| x == c) {
                codis.push((c.clone(), self.t(&format!("opt.{c}"))));
            }
        }
        let mut ingressos = vec![];
        let mut despeses = vec![];
        for (codi, nom) in &codis {
            let (ri, rd) = real.get(codi).copied().unwrap_or_default();
            let pi = previst.get(&(codi.clone(), "ingres".into())).copied().unwrap_or(0.0);
            let pd = previst.get(&(codi.clone(), "despesa".into())).copied().unwrap_or(0.0);
            let linia = |tipus: &str, previst: f64, real: f64| LiniaPressupost {
                categoria: codi.clone(),
                nom: nom.clone(),
                tipus: tipus.into(),
                previst: round2(previst),
                real: round2(real),
            };
            ingressos.push(linia("ingres", pi, ri));
            despeses.push(linia("despesa", pd, rd));
        }
        let suma = |v: &[LiniaPressupost], f: fn(&LiniaPressupost) -> f64| round2(v.iter().map(f).sum());
        let mut anys: Vec<i32> = (hui - 3..=hui + 1).collect();
        let mut st = self.conn.prepare("SELECT DISTINCT exercici FROM pressupostos")?;
        for a in st.query_map([], |r| r.get::<_, i32>(0))? {
            let a = a?;
            if !anys.contains(&a) {
                anys.push(a);
            }
        }
        if !anys.contains(&any) {
            anys.push(any);
        }
        anys.sort_unstable();
        Ok(Pressupost {
            any,
            anys,
            buit: previst.values().all(|x| *x == 0.0),
            previst_ingressos: suma(&ingressos, |l| l.previst),
            previst_despeses: suma(&despeses, |l| l.previst),
            real_ingressos: suma(&ingressos, |l| l.real),
            real_despeses: suma(&despeses, |l| l.real),
            ingressos,
            despeses,
        })
    }

    /// Guarda tot el pressupost d'un any (les línies a zero s'esborren)
    pub fn desa_pressupost(&mut self, any: i32, linies: &[ImportPressupost]) -> Result<()> {
        self.requereix("economia.edit")?;
        if !(2000..=2100).contains(&any) {
            return Err(Error::validacio(None, self.t("err.exercici")));
        }
        for l in linies {
            if !["ingres", "despesa"].contains(&l.tipus.as_str()) || !l.import.is_finite() || l.import < 0.0 {
                return Err(Error::validacio(None, self.t("err.import_positiu")));
            }
        }
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM pressupostos WHERE exercici = ?", [any])?;
        {
            let mut st = tx.prepare("INSERT INTO pressupostos(exercici, categoria, tipus, import) VALUES (?, ?, ?, ?)")?;
            for l in linies.iter().filter(|l| l.import > 0.0) {
                st.execute(params![any, l.categoria, l.tipus, round2(l.import)])?;
            }
        }
        tx.commit()?;
        self.audita("modifica", Some("pressupostos"), None, Some(&any.to_string()))
    }

    /// Una proposta per a començar: el pressupost de l'any d'abans o, si no n'hi havia, el que es va ingressar i gastar
    pub fn proposta_pressupost(&self, any: i32) -> Result<Vec<ImportPressupost>> {
        self.requereix("economia.view")?;
        let mut v = vec![];
        let mut st = self
            .conn
            .prepare("SELECT categoria, tipus, import FROM pressupostos WHERE exercici = ? AND import > 0")?;
        for x in st.query_map([any - 1], |r| {
            Ok(ImportPressupost {
                categoria: r.get(0)?,
                tipus: r.get(1)?,
                import: r.get(2)?,
            })
        })? {
            v.push(x?);
        }
        if v.is_empty() {
            for (c, (i, d)) in self.real_per_categoria(any - 1)? {
                for (tipus, import) in [("ingres", i), ("despesa", d)] {
                    if import > 0.0 {
                        // Arredonit a la desena: és una previsió, no un compte
                        v.push(ImportPressupost {
                            categoria: c.clone(),
                            tipus: tipus.into(),
                            import: (import / 10.0).round() * 10.0,
                        });
                    }
                }
            }
        }
        Ok(v)
    }
}

/// L'evolució dels últims anys, per a les gràfiques: persones (a 31 de desembre, o hui per a l'any en curs) i diners
#[derive(Debug, Clone, Serialize)]
pub struct Evolucio {
    pub anys: Vec<i32>,
    pub socis: Vec<i64>,
    pub alumnes: Vec<i64>,
    pub musics: Vec<i64>,
    /// Buits si no es pot vore l'economia
    pub ingressos: Vec<f64>,
    pub despeses: Vec<f64>,
}

impl Compas {
    pub fn evolucio(&self) -> Result<Evolucio> {
        self.requereix("societat.view")?;
        let hui = chrono::Local::now().date_naive();
        let any_hui = chrono::Datelike::year(&hui);
        // Des del primer any amb dades, com a molt sis anys
        let primer: Option<String> = self.conn.query_row(
            "SELECT MIN(d) FROM (SELECT MIN(data_alta) AS d FROM socis UNION ALL SELECT MIN(data_alta) FROM alumnes \
             UNION ALL SELECT MIN(data_alta) FROM membres UNION ALL SELECT MIN(data) FROM moviments \
             UNION ALL SELECT MIN(data_emissio) FROM rebuts)",
            [],
            |r| r.get(0),
        )?;
        let primer = primer
            .and_then(|d| d.get(0..4).and_then(|a| a.parse::<i32>().ok()))
            .unwrap_or(any_hui);
        let anys: Vec<i32> = (primer.max(any_hui - 5)..=any_hui).collect();
        let mut e = Evolucio {
            anys: anys.clone(),
            socis: vec![],
            alumnes: vec![],
            musics: vec![],
            ingressos: vec![],
            despeses: vec![],
        };
        let economia = self.pot("economia.view");
        for a in anys {
            let dia = if a == any_hui { crate::avui() } else { format!("{a}-12-31") };
            let compta = |sql: &str| -> Result<i64> { Ok(self.conn.query_row(sql, [&dia], |r| r.get(0))?) };
            // D'alta eixe dia: ja havia entrat i encara no se n'havia anat
            let condicio = "COALESCE(data_alta, '0000') <= ?1 AND ((data_baixa IS NULL AND estat = 'actiu') OR data_baixa > ?1)";
            e.socis.push(compta(&format!("SELECT COUNT(*) FROM socis WHERE {condicio}"))?);
            e.alumnes.push(compta(&format!("SELECT COUNT(*) FROM alumnes WHERE {condicio}"))?);
            e.musics
                .push(compta(&format!("SELECT COUNT(DISTINCT persona_id) FROM membres WHERE {condicio}"))?);
            if economia {
                let (mut i, mut d) = (0.0, 0.0);
                for m in self.moviments_any(a)? {
                    if m.import > 0.0 {
                        i += m.import;
                    } else {
                        d -= m.import;
                    }
                }
                e.ingressos.push(round2(i));
                e.despeses.push(round2(d));
            }
        }
        Ok(e)
    }
}
