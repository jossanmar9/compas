// Xifrat de les còpies externes amb contrasenya: el mateix format que la versió PHP (src/xifrat.php, libsodium)
//   "COMPASX1" | sal (16) | opslimit (4, LE) | memlimit en KiB (4, LE) | capçalera secretstream (24) | blocs
//   cada bloc: longitud (4, LE) + bloc xifrat (XChaCha20-Poly1305 secretstream); l'últim porta l'etiqueta FINAL.
// La clau es deriva de la contrasenya amb Argon2id (com crypto_pwhash de libsodium).
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::{Error, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use crypto_secretstream::{Header, Key, PullStream, PushStream, Tag};
use rand::RngCore;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

pub const MAGIC: &[u8; 8] = b"COMPASX1";
pub const EXTENSIO: &str = ".xifrat";
const BLOC: usize = 1_048_576;
const SAL: usize = 16;
const ABYTES: usize = 17;
/// SODIUM_CRYPTO_PWHASH_OPSLIMIT_INTERACTIVE i MEMLIMIT_INTERACTIVE (64 MiB)
pub const OPS_INTERACTIVE: u32 = 2;
pub const MEM_INTERACTIVE: u32 = 67_108_864;

/// Clau de 32 bytes a partir de la contrasenya (Argon2id v1.3, un fil, com libsodium)
pub fn deriva_clau(contrasenya: &str, sal: &[u8], ops: u32, mem_bytes: u32) -> Result<[u8; 32]> {
    let params = Params::new(mem_bytes / 1024, ops, 1, Some(32)).map_err(|e| Error::Fitxer(e.to_string()))?;
    let mut clau = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(contrasenya.as_bytes(), sal, &mut clau)
        .map_err(|e| Error::Fitxer(e.to_string()))?;
    Ok(clau)
}

pub fn sal_nova() -> [u8; SAL] {
    let mut s = [0u8; SAL];
    rand::rngs::OsRng.fill_bytes(&mut s);
    s
}

pub fn es_xifrat(fitxer: &Path) -> bool {
    let mut m = [0u8; 8];
    File::open(fitxer).and_then(|mut f| f.read_exact(&mut m)).is_ok() && &m == MAGIC
}

/// Xifra un fitxer amb una clau ja derivada (la que es guarda a la configuració) i la seua sal
pub fn xifra_fitxer(origen: &Path, desti: &Path, clau: &[u8; 32], sal: &[u8]) -> Result<()> {
    let mut entrada = BufReader::new(File::open(origen)?);
    let mut eixida = BufWriter::new(File::create(desti)?);
    let (capcalera, mut estat) = PushStream::init(rand::rngs::OsRng, &Key::from(*clau));
    eixida.write_all(MAGIC)?;
    eixida.write_all(sal)?;
    eixida.write_all(&OPS_INTERACTIVE.to_le_bytes())?;
    eixida.write_all(&(MEM_INTERACTIVE / 1024).to_le_bytes())?;
    eixida.write_all(capcalera.as_ref())?;
    let mida = std::fs::metadata(origen)?.len();
    let mut llegit: u64 = 0;
    loop {
        let mut bloc = Vec::with_capacity(BLOC + ABYTES);
        (&mut entrada).take(BLOC as u64).read_to_end(&mut bloc)?;
        llegit += bloc.len() as u64;
        let fi = llegit >= mida || bloc.len() < BLOC;
        estat
            .push(&mut bloc, &[], if fi { Tag::Final } else { Tag::Message })
            .map_err(|_| Error::Fitxer("xifrat".into()))?;
        eixida.write_all(&(bloc.len() as u32).to_le_bytes())?;
        eixida.write_all(&bloc)?;
        if fi {
            break;
        }
    }
    eixida.flush()?;
    Ok(())
}

/// Desxifra amb la contrasenya. Torna false si la contrasenya no és correcta o el fitxer està danyat (i no deixa res).
pub fn desxifra_fitxer(origen: &Path, desti: &Path, contrasenya: &str) -> Result<bool> {
    let ok = desxifra(origen, desti, contrasenya).unwrap_or(false);
    if !ok {
        let _ = std::fs::remove_file(desti);
    }
    Ok(ok)
}

fn desxifra(origen: &Path, desti: &Path, contrasenya: &str) -> Result<bool> {
    let mut entrada = BufReader::new(File::open(origen)?);
    let mut cap = [0u8; 8 + SAL + 8 + Header::BYTES];
    if entrada.read_exact(&mut cap).is_err() || &cap[..8] != MAGIC {
        return Ok(false);
    }
    let sal = &cap[8..8 + SAL];
    let ops = u32::from_le_bytes(cap[24..28].try_into().unwrap());
    let mem = (u32::from_le_bytes(cap[28..32].try_into().unwrap()) as u64) * 1024;
    // Límits raonables perquè un fitxer manipulat no bloquege l'ordinador (com a PHP)
    if !(1..=10).contains(&ops) || !(8192..=1_073_741_824).contains(&mem) {
        return Ok(false);
    }
    let clau = deriva_clau(contrasenya, sal, ops, mem as u32)?;
    let capcalera = Header::try_from(&cap[32..]).map_err(|_| Error::Fitxer("capçalera".into()))?;
    let mut estat = PullStream::init(capcalera, &Key::from(clau));
    let mut eixida = BufWriter::new(File::create(desti)?);
    loop {
        let mut l = [0u8; 4];
        if entrada.read_exact(&mut l).is_err() {
            return Ok(false);
        }
        let n = u32::from_le_bytes(l) as usize;
        if !(ABYTES..=BLOC + 64).contains(&n) {
            return Ok(false);
        }
        let mut bloc = vec![0u8; n];
        if entrada.read_exact(&mut bloc).is_err() {
            return Ok(false);
        }
        let Ok(tag) = estat.pull(&mut bloc, &[]) else { return Ok(false) };
        eixida.write_all(&bloc)?;
        if tag == Tag::Final {
            // No ha de quedar res darrere de l'últim bloc
            let mut resta = [0u8; 1];
            let ok = entrada.read(&mut resta)? == 0;
            eixida.flush()?;
            return Ok(ok);
        }
    }
}

#[cfg(test)]
mod proves {
    use super::*;

    #[test]
    fn xifra_i_desxifra() {
        let d = tempfile::tempdir().unwrap();
        let (a, x, b) = (d.path().join("a.db"), d.path().join("a.db.xifrat"), d.path().join("b.db"));
        // Més d'un bloc, per a provar-ne diversos
        let dades: Vec<u8> = (0..(BLOC + 12345)).map(|i| (i % 251) as u8).collect();
        std::fs::write(&a, &dades).unwrap();
        let sal = sal_nova();
        // En les proves, una clau barata (el format guarda els límits de PHP, però la clau és la mateixa per a ops/mem iguals)
        let clau = deriva_clau("contrasenya-de-prova", &sal, OPS_INTERACTIVE, MEM_INTERACTIVE).unwrap();
        xifra_fitxer(&a, &x, &clau, &sal).unwrap();
        assert!(es_xifrat(&x));
        assert!(!desxifra_fitxer(&x, &b, "dolenta").unwrap());
        assert!(!b.exists());
        assert!(desxifra_fitxer(&x, &b, "contrasenya-de-prova").unwrap());
        assert_eq!(std::fs::read(&b).unwrap(), dades);
        // Un fitxer tallat no es dona per bo
        let mut tallat = std::fs::read(&x).unwrap();
        tallat.truncate(tallat.len() - 10);
        std::fs::write(&x, tallat).unwrap();
        assert!(!desxifra_fitxer(&x, &b, "contrasenya-de-prova").unwrap());
    }
}
