
use ara1163::grafico::grafico_svg;
use ara1163::json::numero;
use ara1163::nucleo::{analisar, demo, Entrada, Resultado};
fn lang_idx(args: &[String]) -> usize {
    for i in 0..args.len() { if args[i] == "--lang" { return match args.get(i + 1).map(|s| s.as_str()) {
        Some("pt") => 1, Some("es") => 2, _ => 0 }; } }
    0
}
fn mostrar(r: &Resultado, week: f64, li: usize) {
    println!("week={} trimester={} progress={}% readiness={} remaining_weeks={}",
        week as i64, r.trimester, r.progress, r.score, r.remaining);
    println!("{}", r.headline[li]);
    for i in &r.items { println!("- {}", i[li]); }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let li = lang_idx(&args);
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => println!("ara1163 1.0.0"),
        Some("demo") => mostrar(&demo(), 24.0, li),
        Some("support") => {
            let texto = std::fs::read_to_string(args.get(1).expect("usage: support <file.json>")).expect("read file");
            let e = Entrada { week: numero(&texto, "week").unwrap_or(0.0),
                sleep: numero(&texto, "sleep").unwrap_or(0.0), tasks: numero(&texto, "tasks").unwrap_or(0.0) };
            match analisar(&e) { Ok(r) => mostrar(&r, e.week, li),
                Err(m) => { eprintln!("error: {}", m); std::process::exit(2); } }
        }
        Some("grafico") => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(destino, grafico_svg()).expect("write chart");
            println!("wrote {}", destino);
        }
        Some("serve") => ara1163::web::serve().expect("serve"),
        _ => { println!("ARA 1163 Pregnancy Support\nusage: ara1163 demo|support <file.json>|grafico [path]|serve|--version [--lang en|pt|es]"); }
    }
}
