
pub fn numero(texto: &str, chave: &str) -> Option<f64> {
    let padrao = format!("\"{}\"", chave);
    let pos = texto.find(&padrao)? + padrao.len();
    let resto = texto[pos..].trim_start().strip_prefix(':')?.trim_start();
    let fim = resto.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(resto.len());
    resto[..fim].parse().ok()
}
