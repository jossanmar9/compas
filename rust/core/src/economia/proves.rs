// Proves de l'economia
// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;

#[test]
fn iban_i_creditor() {
    assert!(iban_valid("ES91 2100 0418 4502 0005 1332"));
    assert!(!iban_valid("ES91 2100 0418 4502 0005 1333"));
    assert!(iban_valid("DE89370400440532013000"));
    assert_eq!(iban_entrada("2100 0418 4502 0005 1332"), "ES9121000418450200051332");
    assert_eq!(iban_format("ES9121000418450200051332"), "ES91 2100 0418 4502 0005 1332");
    assert_eq!(iban_amagat("ES9121000418450200051332"), "ES91 •••• 1332");
    assert!(bic_valid("caixesbbxxx") && bic_valid("CAIXESBB") && !bic_valid("CAIX"));
    // Exemple de l'AEB: NIF G12345678 → ES91000G12345678? calculat amb la mateixa regla que PHP
    let id = identificador_creditor("G12345678", "000");
    assert!(id.starts_with("ES") && id.ends_with("000G12345678") && id.len() == 16, "{id}");
    assert_eq!(
        text_sepa("Societat Musical «La Lira» d'Alcàsser · Ñ & ç", 70),
        "Societat Musical La Lira d'Alcasser . N + c"
    );
    assert_eq!(id_sepa("REM-20260101-001 ab", 35), "REM-20260101-001ab");
    assert_eq!(euros(1234.5), "1.234,50 €");
    assert_eq!(euros(-3.0), "-3,00 €");
    assert_eq!(euros(0.005), "0,01 €");
    assert_eq!(round2(-2.675), -2.68);
    assert_eq!(round2(1.005), 1.01);
    assert_eq!(fmt_pct(10.0), "10 %");
    assert_eq!(fmt_pct(12.5), "12,5 %");
}
