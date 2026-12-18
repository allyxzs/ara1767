//! Local server (std TcpListener) + trilingual page.
use crate::nucleo::{build, demo_json, parse_input, report_json};
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PORT: u16 = 17670;
pub fn health_json() -> String { format!("{{\"ok\":true,\"agente\":\"ara1767\",\"porta\":{}}}", PORT) }
pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1767 — Chess Training Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#f8717133,transparent),#0a0d14;color:#f3f6fb;min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,5vw,46px);margin:4px 0}.sub{color:#aeb9c9;max-width:640px}
.badge{color:#f87171;font-weight:800;letter-spacing:.18em}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);padding:5px;border-radius:999px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:#f3f6fb;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#f87171;color:#14100a}
.card{background:rgba(18,24,38,.74);border:1px solid #f8717155;border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.45)}
.grid{display:grid;gap:18px;margin-top:20px;grid-template-columns:1.15fr 1fr}@media(max-width:820px){.grid{grid-template-columns:1fr}}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:12px}
.metric{background:rgba(255,255,255,.05);border-radius:18px;padding:16px}
.metric b{font-size:clamp(23px,4vw,35px);display:block;color:#f87171;overflow-wrap:anywhere}
.metric span,.fld span{color:#aeb9c9;font-size:13px}
.fld{display:flex;flex-direction:column;gap:6px;flex:1 1 140px}
input{background:#0a0d14;border:1px solid #33415c;color:#f3f6fb;border-radius:12px;padding:12px;font-size:16px;width:100%}
form{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
button.go{background:#f87171;color:#14100a;border:0;border-radius:999px;padding:13px 26px;font-weight:800;cursor:pointer}
table{width:100%;border-collapse:collapse}td{padding:9px 6px;border-bottom:1px solid rgba(255,255,255,.08);overflow-wrap:anywhere}
td:last-child{text-align:right;font-weight:700}
footer{color:#aeb9c9;margin-top:22px;font-size:13px}svg{width:100%;height:auto;display:block}
</style></head><body><div class="wrap">
<header><div><div class="badge">ARA 1767</div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><div id="hero"></div>
<div class="metrics" id="metrics" style="margin-top:16px"></div></section>
<section class="card"><h2 data-i18n="calculate"></h2>
<form id="form"><label class="fld"><span data-i18n="in_rating"></span><input id="f_rating" type="number" step="any" value="1450"></label><label class="fld"><span data-i18n="in_target"></span><input id="f_target" type="number" step="any" value="1700"></label><label class="fld"><span data-i18n="in_minutes_day"></span><input id="f_minutes_day" type="number" step="any" value="45"></label><label class="fld"><span data-i18n="in_days_week"></span><input id="f_days_week" type="number" step="any" value="5"></label><label class="fld"><span data-i18n="in_puzzles_attempted"></span><input id="f_puzzles_attempted" type="number" step="any" value="120"></label><label class="fld"><span data-i18n="in_puzzles_solved"></span><input id="f_puzzles_solved" type="number" step="any" value="78"></label><button class="go" type="submit" data-i18n="calculate"></button></form>
<h3 data-i18n="result"></h3><div id="rows"></div>
<p class="sub" data-i18n="note"></p></section>
</div>
<footer data-i18n="footer"></footer></div>
<script>
const I18N = {"en": {"title": "Chess Training Planner", "subtitle": "Chess tactics, openings and rating training planner — local and private.", "hero": "Tactics board — weekly split", "calculate": "Plan training", "result": "Weekly plan", "note": "Weekly minutes are split between tactics, openings, endgames and reviewed games; weaker puzzle accuracy shifts time toward tactics. The weeks estimate is a rough planning aid, not a rating promise.", "footer": "ARA 1767 · 127.0.0.1:17670 · no data leaves this machine", "in_rating": "Current rating", "in_target": "Target rating", "in_minutes_day": "Minutes / day", "in_days_week": "Days / week", "in_puzzles_attempted": "Puzzles attempted", "in_puzzles_solved": "Puzzles solved", "m_weekly_min": "Minutes / week", "m_accuracy": "Puzzle accuracy", "m_gap": "Rating gap", "m_weeks_est": "Est. weeks to target", "r_tactics_min": "Tactics (min/week)", "r_openings_min": "Openings (min/week)", "r_endgame_min": "Endgames (min/week)", "r_games_min": "Reviewed games (min/week)", "r_recommendation": "Recommendation", "rec_tactics_first": "Tactics first — most rating leaks at this level are one-move blunders", "rec_balanced_plan": "Balanced plan — keep all four blocks and review every loss", "rec_endgame_focus": "Endgames deserve more time at your rating — drill rook endings", "rec_raise_accuracy": "Slow down on puzzles — accuracy beats volume for learning"}, "pt": {"title": "Planejador de Treino de Xadrez", "subtitle": "Planejador de tática, aberturas e treino de rating no xadrez — local e privado.", "hero": "Tabuleiro de tática — divisão semanal", "calculate": "Planejar treino", "result": "Plano semanal", "note": "Os minutos semanais se dividem entre tática, aberturas, finais e partidas revisadas; precisão menor nos puzzles desloca tempo para tática. A estimativa de semanas é ajuda de planejamento, não promessa de rating.", "footer": "ARA 1767 · 127.0.0.1:17670 · nenhum dado sai desta máquina", "in_rating": "Rating atual", "in_target": "Rating alvo", "in_minutes_day": "Minutos / dia", "in_days_week": "Dias / semana", "in_puzzles_attempted": "Puzzles tentados", "in_puzzles_solved": "Puzzles resolvidos", "m_weekly_min": "Minutos / semana", "m_accuracy": "Precisão nos puzzles", "m_gap": "Distância de rating", "m_weeks_est": "Semanas estimadas até o alvo", "r_tactics_min": "Tática (min/semana)", "r_openings_min": "Aberturas (min/semana)", "r_endgame_min": "Finais (min/semana)", "r_games_min": "Partidas revisadas (min/semana)", "r_recommendation": "Recomendação", "rec_tactics_first": "Tática primeiro — a maioria das perdas de rating neste nível são erros de um lance", "rec_balanced_plan": "Plano equilibrado — mantenha os quatro blocos e revise cada derrota", "rec_endgame_focus": "Finais merecem mais tempo no seu rating — treine finais de torre", "rec_raise_accuracy": "Desacelere nos puzzles — precisão vale mais que volume para aprender"}, "es": {"title": "Planificador de Entrenamiento de Ajedrez", "subtitle": "Planificador de táctica, aperturas y entrenamiento de rating en ajedrez — local y privado.", "hero": "Tablero de táctica — división semanal", "calculate": "Planificar entrenamiento", "result": "Plan semanal", "note": "Los minutos semanales se dividen entre táctica, aperturas, finales y partidas revisadas; menor precisión en puzzles mueve tiempo a táctica. La estimación de semanas es una ayuda de planificación, no una promesa de rating.", "footer": "ARA 1767 · 127.0.0.1:17670 · ningún dato sale de esta máquina", "in_rating": "Rating actual", "in_target": "Rating objetivo", "in_minutes_day": "Minutos / día", "in_days_week": "Días / semana", "in_puzzles_attempted": "Puzzles intentados", "in_puzzles_solved": "Puzzles resueltos", "m_weekly_min": "Minutos / semana", "m_accuracy": "Precisión en puzzles", "m_gap": "Distancia de rating", "m_weeks_est": "Semanas estimadas al objetivo", "r_tactics_min": "Táctica (min/semana)", "r_openings_min": "Aperturas (min/semana)", "r_endgame_min": "Finales (min/semana)", "r_games_min": "Partidas revisadas (min/semana)", "r_recommendation": "Recomendación", "rec_tactics_first": "Táctica primero — la mayoría de pérdidas de rating en este nivel son errores de una jugada", "rec_balanced_plan": "Plan equilibrado — mantén los cuatro bloques y revisa cada derrota", "rec_endgame_focus": "Los finales merecen más tiempo en tu rating — practica finales de torre", "rec_raise_accuracy": "Baja el ritmo en puzzles — la precisión vale más que el volumen para aprender"}};
const FIELDS = ["rating", "target", "minutes_day", "days_week", "puzzles_attempted", "puzzles_solved"];
let lang = localStorage.getItem("ara1767-lang") || "en";
let last = null;
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(el => el.textContent = t(el.dataset.i18n));
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === lang));
  if (last) render(last);
}
document.querySelectorAll(".langs button").forEach(b => b.onclick = () => {
  lang = b.dataset.lang; localStorage.setItem("ara1767-lang", lang); applyLang();
});
function hero(d){const pcs=['♜','♞','♝','♛','♚','♝','♞','♜'];let s='<svg viewBox="0 0 700 300">';
for(let r=0;r<8;r++)for(let c=0;c<8;c++){const x=190+c*40,y=10+r*35;s+='<rect x="'+x+'" y="'+y+'" width="40" height="35" fill="'+((r+c)%2?'rgba(248,113,113,.35)':'rgba(255,255,255,.10)')+'"/>';
if(r===0||r===7)s+='<text x="'+(x+20)+'" y="'+(y+26)+'" text-anchor="middle" font-size="24" fill="'+(r?'#fff':'#f87171')+'">'+pcs[c]+'</text>';
if(r===1||r===6)s+='<text x="'+(x+20)+'" y="'+(y+26)+'" text-anchor="middle" font-size="22" fill="'+(r===6?'#fff':'#f87171')+'">♟</text>';}
const mx=Math.max(...d.hero.values,1);d.hero.values.forEach((v,i)=>{s+='<rect x="20" y="'+(30+i*62)+'" width="'+(140*v/mx)+'" height="24" rx="12" fill="#f87171" opacity="'+(0.5+0.14*i)+'"/><text x="20" y="'+(22+i*62)+'" fill="#fecaca" font-size="13">'+d.hero.labels[i]+' '+v+'m</text>';});
return s+'</svg>';}
function render(d){
  last = d;
  document.getElementById("metrics").innerHTML = d.metrics.map(m =>
    '<div class="metric"><b>'+m.v+'</b><span>'+t("m_"+m.k)+'</span></div>').join("");
  document.getElementById("rows").innerHTML = "<table>" + d.rows.map(r =>
    '<tr><td>'+t("r_"+r.k)+'</td><td>'+(String(r.v).startsWith("@") ? t(String(r.v).slice(1)) : r.v)+'</td></tr>').join("") + "</table>";
  document.getElementById("hero").innerHTML = hero(d);
}
async function load(){ const r = await fetch("/api/demo"); render(await r.json()); }
document.getElementById("form").onsubmit = async e => {
  e.preventDefault();
  const body = {};
  FIELDS.forEach(f => body[f] = parseFloat(document.getElementById("f_"+f).value));
  const r = await fetch("/api/plan", {method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
  render(await r.json());
};
applyLang(); load();
</script></body></html>
"####;
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let msg = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, body.len(), body);
    let _ = stream.write_all(msg.as_bytes());
}
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1767 on http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 16384];
        let read = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..read]).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET / ") || first.starts_with("GET / HTTP") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json", &health_json());
        } else if first.starts_with("GET /api/demo") {
            respond(&mut stream, "200 OK", "application/json", &demo_json());
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("{}");
            respond(&mut stream, "200 OK", "application/json", &report_json(&build(parse_input(body))));
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
    Ok(())
}
