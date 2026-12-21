// Configuració de l'entitat: dades, tipus, exercici, idioma, logotip i mòduls (com src/pages/admin.php)
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::{db, textos, Compas, Error, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Dades de l'entitat (claus de la taula config, les mateixes que a PHP)
pub const CAMPS: [&str; 7] = [
    "societat_nom",
    "societat_cif",
    "societat_adreca",
    "societat_poblacio",
    "societat_telefon",
    "societat_email",
    "societat_web",
];
pub const CAMPS_DOCUMENTS: [&str; 3] = ["certificat_signant", "certificat_carrec", "certificat_president"];
pub const TEXTOS_LLARGS: [&str; 4] = ["consentiment_extra", "full_alta_intro", "full_alta_peu", "cessio_condicions"];
pub const MODULS: [&str; 16] = [
    "escola",
    "agrupacions",
    "repertori",
    "instruments",
    "uniformes",
    "economia",
    "loteria",
    "caixa",
    "junta",
    "documents",
    "comunicats",
    "subvencions",
    "activitats",
    "llicencies",
    "entitats",
    "carrecs_festa",
];
/// Formats de logotip (com LOGO_TIPUS de PHP): el fitxer és <dades>/logo.<extensió>
const LOGOS: [(&str, &str); 4] = [
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("webp", "image/webp"),
    ("gif", "image/gif"),
];
const LOGO_MAX: u64 = 3 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Configuracio {
    /// clau → valor (dades de l'entitat, dades per als documents i textos llargs)
    pub valors: std::collections::HashMap<String, String>,
    pub idioma: String,
    pub tipus_entitat: String,
    pub mes_exercici: i64,
    /// En canviar el tipus d'entitat, aplicar també els seus mòduls i el seu mes d'inici
    #[serde(default)]
    pub aplica_moduls: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Modul {
    pub clau: String,
    pub actiu: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct InfoSistema {
    pub versio: String,
    pub sqlite: String,
    pub carpeta: String,
    pub mida_bd: u64,
}

impl Compas {
    pub fn configuracio(&self) -> Result<Configuracio> {
        self.requereix("config.manage")?;
        let mut valors = std::collections::HashMap::new();
        for c in CAMPS.iter().chain(CAMPS_DOCUMENTS.iter()).chain(TEXTOS_LLARGS.iter()) {
            if let Some(v) = self.config(c)? {
                valors.insert(c.to_string(), v);
            }
        }
        Ok(Configuracio {
            valors,
            idioma: self.config("idioma")?.unwrap_or_else(|| "ca".into()),
            tipus_entitat: self.tipus_entitat(),
            mes_exercici: self
                .config("mes_exercici")?
                .and_then(|m| m.parse().ok())
                .filter(|m| (1..=12).contains(m))
                .unwrap_or(1),
            aplica_moduls: false,
        })
    }

    pub fn desa_configuracio(&mut self, c: &Configuracio) -> Result<()> {
        self.requereix("config.manage")?;
        let nom = c.valors.get("societat_nom").map(|s| s.trim()).unwrap_or("");
        if nom.is_empty() {
            return Err(Error::validacio(
                Some("societat_nom"),
                self.tf("err.obligatori", &[&self.t("camp.societat_nom")]),
            ));
        }
        let tx = self.conn.unchecked_transaction()?;
        for (claus, max) in [(&CAMPS[..], 200), (&CAMPS_DOCUMENTS[..], 200), (&TEXTOS_LLARGS[..], 3000)] {
            for k in claus {
                let v: Option<String> = c
                    .valors
                    .get(*k)
                    .map(|s| s.trim().chars().take(max).collect::<String>())
                    .filter(|s| !s.is_empty());
                db::desa_config(&tx, k, v.as_deref())?;
            }
        }
        db::desa_config(&tx, "idioma", Some(textos::idioma_valid(&c.idioma)))?;
        let paquet = textos::paquet(self.idioma());
        let mut amb_moduls = false;
        if c.tipus_entitat != self.tipus_entitat() {
            if let Some(info) = paquet.tipus.get(&c.tipus_entitat) {
                db::desa_config(&tx, "tipus_entitat", Some(&c.tipus_entitat))?;
                if c.aplica_moduls {
                    amb_moduls = true;
                    let d = info.moduls_desactivats.join(",");
                    db::desa_config(&tx, "moduls_desactivats", if d.is_empty() { None } else { Some(&d) })?;
                    db::desa_config(&tx, "mes_exercici", Some(&info.mes_exercici.to_string()))?;
                }
                // Les categories d'edat del tipus, si encara no n'hi ha cap
                if tx.query_row("SELECT COUNT(*) FROM categories", [], |r| r.get::<_, i64>(0))? == 0 {
                    for (i, cat) in info.categories.iter().enumerate() {
                        tx.execute(
                            "INSERT INTO categories(nom, edat_min, edat_max, ordre) VALUES(?, ?, ?, ?)",
                            params![cat.nom, cat.edat_min, cat.edat_max, (i as i64 + 1) * 10],
                        )?;
                    }
                }
            }
        }
        if !amb_moduls && (1..=12).contains(&c.mes_exercici) {
            db::desa_config(&tx, "mes_exercici", Some(&c.mes_exercici.to_string()))?;
        }
        tx.commit()?;
        self.audita("modifica", Some("config"), None, None)
    }

    pub fn moduls(&self) -> Result<Vec<Modul>> {
        let desactivats = self.config("moduls_desactivats")?.unwrap_or_default();
        let desactivats: Vec<&str> = desactivats.split(',').collect();
        Ok(MODULS
            .iter()
            .map(|m| Modul {
                clau: m.to_string(),
                actiu: !desactivats.contains(m),
            })
            .collect())
    }

    pub fn desa_moduls(&mut self, actius: &[String]) -> Result<()> {
        self.requereix("config.manage")?;
        let d: Vec<&str> = MODULS.iter().copied().filter(|m| !actius.iter().any(|a| a == m)).collect();
        let d = d.join(",");
        db::desa_config(&self.conn, "moduls_desactivats", if d.is_empty() { None } else { Some(&d) })?;
        self.audita("modifica", Some("config"), None, Some("moduls"))
    }

    /// Marca les dades com a dades d'exemple («Prova-ho amb dades d'exemple»): l'app ho diu i deixa esborrar-les
    pub fn marca_exemple(&mut self) -> Result<()> {
        db::desa_config(&self.conn, "dades_exemple", Some("1"))
    }

    /// Mode bàsic: per a tota l'entitat (el menú amaga el que és avançat; es pot tornar a activar quan es vulga)
    pub fn desa_mode_basic(&mut self, actiu: bool) -> Result<()> {
        self.requereix("config.manage")?;
        db::desa_config(&self.conn, "mode_basic", if actiu { Some("1") } else { None })?;
        self.audita("modifica", Some("config"), None, Some("mode_basic"))
    }

    pub(crate) fn fitxer_logo(&self) -> Option<std::path::PathBuf> {
        let d = self.dades().ok()?;
        LOGOS.iter().map(|(e, _)| d.join(format!("logo.{e}"))).find(|f| f.is_file())
    }

    /// El logotip com a «data:» per a mostrar-lo (o None)
    pub fn logo(&self) -> Result<Option<String>> {
        let Some(f) = self.fitxer_logo() else { return Ok(None) };
        let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("");
        let mime = LOGOS.iter().find(|(e, _)| *e == ext).map(|(_, m)| *m).unwrap_or("image/png");
        Ok(Some(format!("data:{mime};base64,{}", B64.encode(std::fs::read(f)?))))
    }

    /// Posa el logotip a partir d'un fitxer (PNG, JPG, WebP o GIF, fins a 3 MB)
    pub fn desa_logo(&mut self, origen: &Path) -> Result<()> {
        self.requereix("config.manage")?;
        let mida = std::fs::metadata(origen)?.len();
        if mida > LOGO_MAX {
            return Err(Error::validacio(Some("logo"), self.t("logo.err_mida")));
        }
        let dades = std::fs::read(origen)?;
        let ext = match dades.as_slice() {
            [0x89, b'P', b'N', b'G', ..] => "png",
            [0xFF, 0xD8, 0xFF, ..] => "jpg",
            [b'G', b'I', b'F', b'8', ..] => "gif",
            [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "webp",
            _ => return Err(Error::validacio(Some("logo"), self.t("logo.err_format"))),
        };
        self.esborra_logo_fitxers()?;
        std::fs::write(self.dades()?.join(format!("logo.{ext}")), dades)?;
        self.audita("modifica", Some("config"), None, Some("logo"))
    }

    fn esborra_logo_fitxers(&self) -> Result<()> {
        while let Some(f) = self.fitxer_logo() {
            std::fs::remove_file(f)?;
        }
        Ok(())
    }

    pub fn esborra_logo(&mut self) -> Result<()> {
        self.requereix("config.manage")?;
        self.esborra_logo_fitxers()?;
        self.audita("modifica", Some("config"), None, Some("logo"))
    }

    pub fn info_sistema(&self) -> Result<InfoSistema> {
        self.requereix("config.manage")?;
        Ok(InfoSistema {
            versio: crate::VERSIO.to_string(),
            sqlite: self.conn.query_row("SELECT sqlite_version()", [], |r| r.get(0))?,
            carpeta: self.dades().map(|d| d.to_string_lossy().to_string()).unwrap_or_default(),
            mida_bd: self.fitxer().and_then(|f| std::fs::metadata(f).ok()).map(|m| m.len()).unwrap_or(0),
        })
    }
}
