pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Pregnancy Support — ARA 1163</title>
<style>
:root{--a:#f5b942;--a2:#ff7a59;--bg:#171106;--card:rgba(255,255,255,.06);--txt:#f4f6fb;--mut:#b9c0d4}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:var(--bg);color:var(--txt)}
main{max-width:1080px;margin:0 auto;padding:22px;display:grid;gap:18px}
.hero{padding:34px;border:1px solid rgba(255,255,255,.14);border-radius:28px;backdrop-filter:blur(10px)}
.hero{border-radius:28px 28px 120px 120px;background:radial-gradient(circle at 50% 115%,var(--a) 0 18%,transparent 19%),linear-gradient(160deg,#2a1a05,var(--card))}
h1{font-size:clamp(2rem,6vw,3.6rem);margin:.1em 0} .sub{color:var(--mut);font-size:1.15rem;max-width:42em}
.pill{display:inline-block;padding:6px 14px;border-radius:999px;border:1px solid var(--a);color:var(--a);font-weight:700}
.langs{display:flex;gap:8px;flex-wrap:wrap;align-items:center} .langs button{border-radius:999px;padding:8px 16px;border:1px solid rgba(255,255,255,.25);background:transparent;color:var(--txt);cursor:pointer;font-weight:700}
.langs button[aria-pressed="true"]{background:var(--a);color:#141414;border-color:var(--a)}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:16px} .card{background:var(--card);border:1px solid rgba(255,255,255,.12);border-radius:22px;padding:22px;backdrop-filter:blur(8px)}
label{display:grid;gap:8px;margin-bottom:14px;color:var(--mut);font-weight:600}
input{padding:13px;border-radius:14px;border:1px solid rgba(255,255,255,.22);background:rgba(0,0,0,.35);color:var(--txt);font-size:1.05rem;width:100%}
.actions{display:flex;gap:10px;flex-wrap:wrap} .actions button{flex:1 1 160px;padding:14px;border-radius:999px;border:0;font-weight:800;cursor:pointer;background:linear-gradient(90deg,var(--a),var(--a2));color:#161616}
.actions button.alt{background:transparent;color:var(--txt);border:1px solid rgba(255,255,255,.3)}
.big{font-size:clamp(3rem,9vw,5.5rem);font-weight:900;color:var(--a);line-height:1} .mut{color:var(--mut)} li{margin:.45em 0} .warn{border-left:4px solid var(--a);padding-left:14px;color:var(--mut)}
</style></head><body><main>
<section class="hero"><span class="pill">ARA 1163 · 127.0.0.1:11630</span>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="langs"><span data-i18n="language"></span>
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></div></section>
<div class="grid">
<section class="card"><label><span data-i18n="f_week"></span><input id="in-week" type="number" step="any" value="24"></label>
<label><span data-i18n="f_sleep"></span><input id="in-sleep" type="number" step="any" value="7.5"></label>
<label><span data-i18n="f_tasks"></span><input id="in-tasks" type="number" step="any" value="6"></label>
<div class="actions">
<button id="run" data-i18n="run"></button><button id="demo" class="alt" data-i18n="demo"></button></div>
<p class="mut" data-i18n="local"></p></section>
<section class="card"><h2 data-i18n="result"></h2><div class="big" id="score">–</div>
<p class="mut"><span data-i18n="score"></span> · <span id="headline"></span></p>
<p id="metrics" class="mut"></p><h3 data-i18n="suggestions"></h3><ul id="items"><li data-i18n="waiting"></li></ul></section>
</div>
<p class="warn" data-i18n="disclaimer"></p>
</main>
<script id="i18n" type="application/json">{"en": {"title": "Pregnancy Support", "subtitle": "Practical, gentle support for each week of pregnancy", "run": "Run analysis", "demo": "Load demo", "result": "Your result", "score": "Score", "suggestions": "Next gentle steps", "local": "Local & private — runs only on 127.0.0.1, no cloud, no telemetry.", "language": "Language", "disclaimer": "Honest limit: this local tool offers general organization and plain-language information only. It does not replace a health professional, diagnosis, or treatment. Seek qualified care for symptoms, pain, bleeding, fever, or urgent concerns.", "waiting": "Fill the fields and run, or load the fixed offline demo.", "error": "Please check the values and try again.", "f_week": "Pregnancy week (1–42)", "f_sleep": "Sleep last night (hours)", "f_tasks": "Support tasks done (0–8)"}, "pt": {"title": "Apoio de Gestantes", "subtitle": "Suporte prático e gentil para cada semana da gestação", "run": "Executar análise", "demo": "Carregar demo", "result": "Seu resultado", "score": "Pontuação", "suggestions": "Próximos passos gentis", "local": "Local e privado — roda só em 127.0.0.1, sem nuvem, sem telemetria.", "language": "Idioma", "disclaimer": "Limite honesto: esta ferramenta local oferece apenas organização geral e informação em linguagem simples. Não substitui profissional de saúde, diagnóstico ou tratamento. Procure atendimento qualificado em caso de sintomas, dor, sangramento, febre ou urgência.", "waiting": "Preencha os campos e execute, ou carregue a demo fixa offline.", "error": "Confira os valores e tente de novo.", "f_week": "Semana de gestação (1–42)", "f_sleep": "Sono da última noite (horas)", "f_tasks": "Tarefas de apoio feitas (0–8)"}, "es": {"title": "Apoyo a Embarazadas", "subtitle": "Apoyo práctico y amable para cada semana del embarazo", "run": "Ejecutar análisis", "demo": "Cargar demo", "result": "Tu resultado", "score": "Puntuación", "suggestions": "Próximos pasos amables", "local": "Local y privado — funciona solo en 127.0.0.1, sin nube ni telemetría.", "language": "Idioma", "disclaimer": "Límite honesto: esta herramienta local ofrece solo organización general e información en lenguaje sencillo. No sustituye a un profesional de salud, diagnóstico ni tratamiento. Busque atención cualificada ante síntomas, dolor, sangrado, fiebre o urgencia.", "waiting": "Completa los campos y ejecuta, o carga la demo fija sin conexión.", "error": "Revisa los valores e inténtalo de nuevo.", "f_week": "Semana de embarazo (1–42)", "f_sleep": "Sueño de anoche (horas)", "f_tasks": "Tareas de apoyo hechas (0–8)"}}</script>
<script>
const I18N=JSON.parse(document.getElementById("i18n").textContent);
let lang=localStorage.getItem("ara1163-lang")||"en"; if(!I18N[lang])lang="en";
let last=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(el=>{el.textContent=I18N[lang][el.dataset.i18n]||el.dataset.i18n;});
 document.querySelectorAll("[data-lang]").forEach(b=>b.setAttribute("aria-pressed",String(b.dataset.lang===lang)));
 if(last)render(last);}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1163-lang",lang);apply();});
function render(r){last=r;document.getElementById("score").textContent=r.score;
 document.getElementById("headline").textContent=r.headline[lang]||r.headline.en;
 document.getElementById("metrics").textContent=Object.entries(r.metrics).map(([k,v])=>k+": "+v).join(" · ");
 document.getElementById("items").innerHTML=r.items.map(i=>"<li>"+(i[lang]||i.en)+"</li>").join("");}
async function post(path,body){try{const r=await fetch(path,{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body||{})});
 if(!r.ok)throw 0; render(await r.json());}catch(e){document.getElementById("items").innerHTML="<li>"+I18N[lang].error+"</li>";}}
document.getElementById("run").onclick=()=>post("/api/support",{"week": Number(document.getElementById("in-week").value), "sleep": Number(document.getElementById("in-sleep").value), "tasks": Number(document.getElementById("in-tasks").value)});
document.getElementById("demo").onclick=async()=>{const r=await fetch("/api/demo");render(await r.json());};
apply();
</script></body></html>
"#;
