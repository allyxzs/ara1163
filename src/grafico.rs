
pub fn grafico_svg() -> String {
    let barras = [("Progress", 60), ("Readiness", 78), ("Sleep", 83), ("Tasks", 75)];
    let mut out = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 720 420\">\n<rect width=\"720\" height=\"420\" fill=\"#171106\"/>\n<text x=\"36\" y=\"52\" fill=\"#f5b942\" font-family=\"sans-serif\" font-size=\"28\" font-weight=\"700\">ARA 1163 - Pregnancy Support (demo)</text>\n");
    for (i, (rotulo, valor)) in barras.iter().enumerate() {
        let y = 96 + i * 76; let w = valor * 5;
        out += &format!("<text x=\"36\" y=\"{}\" fill=\"#f4f6fb\" font-family=\"sans-serif\" font-size=\"19\">{}</text>\n<rect x=\"190\" y=\"{}\" width=\"{}\" height=\"34\" rx=\"10\" fill=\"#f5b942\"/>\n<text x=\"{}\" y=\"{}\" fill=\"#ffb3ab\" font-family=\"sans-serif\" font-size=\"19\">{}%</text>\n",
            y + 24, rotulo, y, w, 202 + w, y + 24, valor);
    }
    out + "</svg>\n"
}
