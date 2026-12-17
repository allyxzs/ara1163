
use ara1163::grafico::grafico_svg;
use ara1163::nucleo::{analisar, demo, Entrada};
use ara1163::pagina::PAGINA;
#[test] fn demo_valores() { let r = demo(); assert_eq!(r.score, 78); assert_eq!(r.trimester, 2);
    assert_eq!(r.progress, 60); assert_eq!(r.remaining, 16); }
#[test] fn trimestres() {
    assert_eq!(analisar(&Entrada{week:8.0,sleep:8.0,tasks:8.0}).unwrap().trimester, 1);
    assert_eq!(analisar(&Entrada{week:30.0,sleep:8.0,tasks:8.0}).unwrap().trimester, 3); }
#[test] fn valida_entrada() {
    assert!(analisar(&Entrada{week:0.0,sleep:8.0,tasks:1.0}).is_err());
    assert!(analisar(&Entrada{week:10.0,sleep:20.0,tasks:1.0}).is_err());
    assert!(analisar(&Entrada{week:10.0,sleep:8.0,tasks:9.0}).is_err()); }
#[test] fn sono_curto_sugere_descanso() {
    let r = analisar(&Entrada{week:10.0,sleep:5.0,tasks:2.0}).unwrap();
    assert!(r.items.iter().any(|i| i[0].contains("rest window")));
    assert!(r.items.iter().any(|i| i[1].contains("descanso"))); }
#[test] fn trilingue_pagina() {
    for trecho in ["localStorage", "ara1163-lang", "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "\"en\":", "\"pt\":", "\"es\":", "Pregnancy Support", "Apoio de Gestantes", "Apoyo a Embarazadas"] {
        assert!(PAGINA.contains(trecho), "missing {}", trecho); }
    // same key set: count "title"/"run"/"disclaimer" keys once per language
    for chave in ["\"title\":", "\"run\":", "\"disclaimer\":", "\"f_week\":"] {
        assert_eq!(PAGINA.matches(chave).count(), 3, "key {}", chave); } }
#[test] fn readmes_trilingues() {
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(std::fs::read_to_string("README.pt-BR.md").unwrap().contains("profissional de saúde"));
    assert!(std::fs::read_to_string("README.es.md").unwrap().contains("profesional de salud")); }
#[test] fn grafico_deterministico() { assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Readiness")); }
