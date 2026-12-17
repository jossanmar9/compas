// Errors de Compàs: el missatge ja va traduït, a punt per a mostrar-lo
// SPDX-License-Identifier: AGPL-3.0-or-later
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Les dades no són vàlides (camp, si se sap, i missatge per a la persona)
    #[error("{missatge}")]
    Validacio { camp: Option<String>, missatge: String },
    /// No té permís per a fer-ho
    #[error("{0}")]
    NoPermes(String),
    #[error("{0}")]
    NoTrobat(String),
    /// Cal entrar primer
    #[error("{0}")]
    SenseSessio(String),
    #[error("{0}")]
    Bd(String),
    #[error("{0}")]
    Fitxer(String),
}

impl Error {
    pub fn validacio(camp: Option<&str>, missatge: impl Into<String>) -> Self {
        Error::Validacio {
            camp: camp.map(str::to_string),
            missatge: missatge.into(),
        }
    }
    pub fn tipus(&self) -> &'static str {
        match self {
            Error::Validacio { .. } => "validacio",
            Error::NoPermes(_) => "no_permes",
            Error::NoTrobat(_) => "no_trobat",
            Error::SenseSessio(_) => "sense_sessio",
            Error::Bd(_) => "bd",
            Error::Fitxer(_) => "fitxer",
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Bd(e.to_string())
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Fitxer(e.to_string())
    }
}

/// A la interfície li arriba com a { tipus, camp, missatge }
impl Serialize for Error {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut st = s.serialize_struct("Error", 3)?;
        st.serialize_field("tipus", self.tipus())?;
        st.serialize_field(
            "camp",
            &match self {
                Error::Validacio { camp, .. } => camp.clone(),
                _ => None,
            },
        )?;
        st.serialize_field("missatge", &self.to_string())?;
        st.end()
    }
}

pub type Result<T> = std::result::Result<T, Error>;
