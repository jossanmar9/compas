// Desfer: després d'esborrar alguna cosa o donar-la de baixa, uns segons per a tornar-la com estava.
// Abans de fer-ho es guarda una foto de les dades (VACUUM INTO desfer.db); si després no ha canviat res més,
// «Desfés» torna a posar la foto. Si entretant s'ha fet un altre canvi, ja no es pot desfer (així no es perd res).
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::{db, Compas, Error, Result};
use std::path::PathBuf;

pub(crate) struct PuntDesfer {
    foto: PathBuf,
    /// Canvis fets en la base de dades just després de l'operació: si n'hi ha més, ja no es desfà
    canvis: u64,
}

impl Compas {
    /// Fa una operació que es podrà desfer (esborrar, donar de baixa…)
    pub fn amb_desfer<T>(&mut self, operacio: impl FnOnce(&mut Compas) -> Result<T>) -> Result<T> {
        self.desfer = None;
        let foto = self.dades()?.join("desfer.db");
        let _ = std::fs::remove_file(&foto);
        self.conn.execute("VACUUM INTO ?1", [foto.to_string_lossy()])?;
        match operacio(self) {
            Ok(r) => {
                self.desfer = Some(PuntDesfer {
                    foto,
                    canvis: self.conn.total_changes(),
                });
                Ok(r)
            }
            Err(e) => {
                let _ = std::fs::remove_file(&foto);
                Err(e)
            }
        }
    }

    /// Torna les dades com estaven abans de l'última operació que es podia desfer
    pub fn desfes(&mut self) -> Result<()> {
        let Some(p) = self.desfer.take() else {
            return Err(Error::validacio(None, self.t("desfer.massa_tard")));
        };
        if self.conn.total_changes() != p.canvis || !p.foto.is_file() {
            let _ = std::fs::remove_file(&p.foto);
            return Err(Error::validacio(None, self.t("desfer.massa_tard")));
        }
        let fitxer = self
            .fitxer()
            .ok_or_else(|| Error::Fitxer("sense base de dades".into()))?
            .to_path_buf();
        self.conn = db::en_memoria()?;
        for s in ["-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{s}", fitxer.display()));
        }
        std::fs::rename(&p.foto, &fitxer).or_else(|_| std::fs::copy(&p.foto, &fitxer).map(|_| ()))?;
        let _ = std::fs::remove_file(&p.foto);
        self.conn = db::obri(&fitxer)?;
        self.audita("desfes", None, None, None)
    }
}
