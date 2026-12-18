<?php
// Exporta els textos de Compàs (src/lang) a JSON per a la versió en Rust (rust/core/lang).
// Així les dues versions diuen les coses igual. Cal tornar-lo a executar quan es canvien els textos:
//   php eines/textos-rust.php
// Copyright (C) 2026 José Vicente Sanjuan
// SPDX-License-Identifier: AGPL-3.0-or-later
declare(strict_types=1);

$arrel = dirname(__DIR__);
require $arrel . '/src/tipus.php';
require $arrel . '/src/lang/vocabulari.php';

$eixida = [];
foreach (['ca', 'es'] as $l) {
    $textos = require $arrel . "/src/lang/$l.php";
    if ($l !== 'ca') {
        $textos += require $arrel . '/src/lang/ca.php';
    }
    ksort($textos);
    $vocabulari = [];
    foreach (array_keys(TIPUS_ENTITAT) as $tipus) {
        $v = vocabulari($tipus, $l);
        ksort($v);
        $vocabulari[$tipus] = $v ?: new stdClass(); // buit: {} i no []
    }
    $tipus = [];
    foreach (TIPUS_ENTITAT as $k => $tp) {
        $tipus[$k] = [
            'nom' => $tp['nom'][$l],
            'descripcio' => $tp['descripcio'][$l],
            'moduls_desactivats' => moduls_desactivats_tipus($k),
            'mes_exercici' => (int)($tp['mes_exercici'] ?? 1),
            'carrecs' => $tp['carrecs'][$l] ?? [],
            'categories' => array_map(fn($c) => ['nom' => $l === 'es' ? $c[1] : $c[0], 'edat_min' => $c[2], 'edat_max' => $c[3]], $tp['categories'] ?? []),
        ];
    }
    $json = json_encode(['textos' => $textos, 'vocabulari' => $vocabulari, 'tipus' => $tipus, 'ordre_tipus' => array_keys(TIPUS_ENTITAT)],
        JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_PRETTY_PRINT);
    file_put_contents($arrel . "/rust/core/lang/$l.json", $json . "\n");
    echo "$l: " . count($textos) . " textos\n";
}
