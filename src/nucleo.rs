
#[derive(Debug, Clone, PartialEq)]
pub struct Entrada { pub week: f64, pub sleep: f64, pub tasks: f64 }
#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub score: i64, pub trimester: i64, pub progress: i64, pub remaining: i64,
    pub headline: [String; 3], pub items: Vec<[String; 3]>,
}
fn s(en: &str, pt: &str, es: &str) -> [String; 3] { [en.into(), pt.into(), es.into()] }
pub fn analisar(e: &Entrada) -> Result<Resultado, String> {
    if !(1.0..=42.0).contains(&e.week) { return Err("week must be 1-42".into()); }
    if !(0.0..=16.0).contains(&e.sleep) { return Err("sleep must be 0-16".into()); }
    if !(0.0..=8.0).contains(&e.tasks) { return Err("tasks must be 0-8".into()); }
    let trimester = if e.week <= 13.0 { 1 } else if e.week <= 27.0 { 2 } else { 3 };
    let progress = ((e.week / 40.0 * 100.0).round() as i64).min(100);
    let score = ((e.tasks / 8.0 * 60.0) + (e.sleep.min(9.0) / 9.0 * 40.0)).round() as i64;
    let remaining = (40.0 - e.week).max(0.0) as i64;
    let headline = if score >= 75 {
        s("Steady support rhythm", "Ritmo de apoio firme", "Ritmo de apoyo firme")
    } else if score >= 50 {
        s("Support is building", "O apoio está se construindo", "El apoyo se está construyendo")
    } else {
        s("Start gently, one task at a time", "Comece com gentileza, uma tarefa de cada vez", "Empieza con amabilidad, una tarea a la vez")
    };
    let mut items = vec![match trimester {
        1 => s("Book the first prenatal appointments and keep documents together.",
               "Marque as primeiras consultas de pré-natal e junte os documentos.",
               "Reserva las primeras citas prenatales y reúne los documentos."),
        2 => s("Plan the support network: who helps with transport, meals and rest.",
               "Planeje a rede de apoio: quem ajuda com transporte, refeições e descanso.",
               "Planifica la red de apoyo: quién ayuda con transporte, comidas y descanso."),
        _ => s("Prepare the hospital bag and confirm the route and contacts.",
               "Prepare a bolsa da maternidade e confirme rota e contatos.",
               "Prepara el bolso del hospital y confirma ruta y contactos."),
    }];
    if e.sleep < 7.0 {
        items.push(s("Protect a rest window today; ask for help with one task.",
                     "Proteja uma janela de descanso hoje; peça ajuda em uma tarefa.",
                     "Protege una ventana de descanso hoy; pide ayuda con una tarea."));
    } else {
        items.push(s("Keep the sleep routine that is working for you.",
                     "Mantenha a rotina de sono que está funcionando para você.",
                     "Mantén la rutina de sueño que te está funcionando."));
    }
    items.push(s("Write down questions for the next appointment with your health professional.",
                 "Anote perguntas para a próxima consulta com seu profissional de saúde.",
                 "Anota preguntas para la próxima cita con tu profesional de salud."));
    Ok(Resultado { score, trimester, progress, remaining, headline, items })
}
pub fn demo() -> Resultado { analisar(&Entrada { week: 24.0, sleep: 7.5, tasks: 6.0 }).unwrap() }
pub fn esc(t: &str) -> String { t.replace('\\', "\\\\").replace('"', "\\\"") }
pub fn resultado_json(r: &Resultado, week: f64) -> String {
    let items: Vec<String> = r.items.iter().map(|i| format!(
        "{{\"en\":\"{}\",\"pt\":\"{}\",\"es\":\"{}\"}}", esc(&i[0]), esc(&i[1]), esc(&i[2]))).collect();
    format!("{{\"score\":{},\"headline\":{{\"en\":\"{}\",\"pt\":\"{}\",\"es\":\"{}\"}},\"items\":[{}],\"metrics\":{{\"week\":{},\"trimester\":{},\"progress%\":{},\"remaining_weeks\":{}}}}}",
        r.score, esc(&r.headline[0]), esc(&r.headline[1]), esc(&r.headline[2]),
        items.join(","), week as i64, r.trimester, r.progress, r.remaining)
}
