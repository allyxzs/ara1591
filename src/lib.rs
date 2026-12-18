//! ARA 1591 — Mediation Session Planner core (standard library only, no external crates).
pub const PORT: u16 = 15910;
pub const DEMO_JSON: &str = r#"{
  "referenceDate": "2026-12-18",
  "items": [
    {
      "label": "Payment schedule",
      "amount": 45,
      "weight": 5,
      "done": true,
      "flag": false,
      "days": 0,
      "group": "money"
    },
    {
      "label": "Delivery deadlines",
      "amount": 30,
      "weight": 4,
      "done": true,
      "flag": false,
      "days": 0,
      "group": "contract"
    },
    {
      "label": "Warranty repairs",
      "amount": 25,
      "weight": 4,
      "done": false,
      "flag": true,
      "days": 3,
      "group": "contract"
    },
    {
      "label": "Public apology wording",
      "amount": 15,
      "weight": 2,
      "done": false,
      "flag": true,
      "days": 5,
      "group": "relationship"
    },
    {
      "label": "Future contract terms",
      "amount": 40,
      "weight": 5,
      "done": false,
      "flag": false,
      "days": 2,
      "group": "contract"
    },
    {
      "label": "Confidentiality of the agreement",
      "amount": 20,
      "weight": 3,
      "done": true,
      "flag": false,
      "days": 0,
      "group": "process"
    }
  ]
}
"#;
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1591 — Mediation Session Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,serif;background:radial-gradient(900px 500px at 80% -10%,#2dd4bf33,#0b0f14 60%);color:#e8edf2}
main{max-width:980px;margin:0 auto;padding:28px 18px 48px}
.glass{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.14);border-radius:22px;backdrop-filter:blur(10px);padding:22px;box-shadow:0 18px 50px rgba(0,0,0,.45)}
h1{font-size:clamp(28px,5vw,46px);margin:.2em 0;color:#2dd4bf} .sub{color:#b9c4d0;line-height:1.55}
.pills{display:flex;flex-wrap:wrap;gap:8px;margin:14px 0}button{border:1px solid #2dd4bf;background:transparent;color:#e8edf2;border-radius:999px;padding:8px 16px;cursor:pointer;font:inherit}
button.on{background:#2dd4bf;color:#0b0f14;font-weight:700} .grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin:16px 0}
.card{background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.12);border-radius:18px;padding:16px} .big{font-size:40px;color:#2dd4bf;font-weight:700}
table{width:100%;border-collapse:collapse}td,th{padding:9px 8px;border-bottom:1px solid rgba(255,255,255,.1);text-align:left;overflow-wrap:anywhere}
.hero{position:relative;height:120px;margin:10px 0 4px}
.notebook .rule{height:26px;border-bottom:1px solid #2dd4bf66} .notebook .candle{position:absolute;right:34px;top:8px;width:14px;height:64px;background:linear-gradient(#2dd4bf,transparent);border-radius:8px;box-shadow:0 0 34px #2dd4bf}
.garden{display:grid;grid-template-columns:repeat(4,1fr);gap:10px} .garden i{border:1px solid #2dd4bf88;border-radius:14px 14px 4px 4px;background:linear-gradient(180deg,#2dd4bf2b,transparent)}
.door{display:flex;gap:14px;align-items:flex-end;justify-content:center} .door .arch{width:110px;height:112px;border:3px solid #2dd4bf;border-bottom:none;border-radius:60px 60px 0 0} .door .col{width:22px;height:96px;background:linear-gradient(#2dd4bf99,transparent);border-radius:6px}
.chairs{display:flex;align-items:center;justify-content:center;gap:26px} .chair{width:74px;height:92px;border:3px solid #2dd4bf;border-radius:16px 16px 6px 6px} .chair.right{transform:scaleX(-1)} .table{width:150px;height:16px;background:#2dd4bf;border-radius:999px;box-shadow:0 0 26px #2dd4bf88}
.scale .beam{position:absolute;left:12%;right:12%;top:26px;height:5px;background:#2dd4bf;transform:rotate(-4deg);border-radius:4px} .scale .post{position:absolute;left:50%;top:26px;width:5px;height:82px;background:#2dd4bf} .pan{position:absolute;top:58px;width:96px;height:34px;border:3px solid #2dd4bf;border-top:none;border-radius:0 0 60px 60px} .pan.left{left:8%} .pan.right{right:8%}
.timeline{display:flex;align-items:center;justify-content:space-between} .timeline:before{content:"";position:absolute;left:4%;right:4%;top:50%;height:4px;background:linear-gradient(90deg,#2dd4bf,transparent)} .timeline span{width:26px;height:26px;border-radius:50%;background:#0b0f14;border:4px solid #2dd4bf;z-index:1}
.small{color:#93a3b4;font-size:14px;line-height:1.55} @media(max-width:560px){.big{font-size:30px}td,th{padding:7px 4px}}
</style></head><body><main>
<div class="pills" role="group" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button>
<button id="run"></button></div>
<section class="glass"><div class="small" id="local"></div><h1 id="title"></h1><p class="sub" id="subtitle"></p>
<div class="hero chairs"><div class="chair left"></div><div class="table"></div><div class="chair right"></div></div>
<div class="grid" id="cards"></div>
<h2 id="itemsH"></h2><div style="overflow-x:auto"><table><thead><tr><th id="thItem"></th><th id="thAmount"></th><th id="thStatus"></th></tr></thead><tbody id="rows"></tbody></table></div>
<h2 id="insightsH"></h2><ul id="insights"></ul>
<p class="small" id="disclaimer"></p></section></main>
<script>
const I18N = {
en: {"title": "ARA 1591 — Mediation Session Planner", "subtitle": "Plan a mediation or conciliation session issue by issue: priorities, minutes per topic, sensitive points and preparation gaps.", "amount": "Minutes", "disclaimer": "Honest limits: this tool only organizes information you provide. It is not legal advice and does not replace a lawyer, public defender, court, mediator, arbitrator, consumer-protection body, funeral or cemetery regulator, or any other qualified professional or official body. Rules, fees, rights and deadlines vary by place and change over time — confirm everything with the competent authority or a qualified professional before acting.", "run": "Run demo", "score": "Score", "total": "Total", "done": "Done", "flagged": "Flagged", "overdue": "Overdue", "items": "Items", "item": "Item", "status": "Status", "insights": "Insights", "local": "Local only · 127.0.0.1", "ready": "Ready", "todo": "Pending"},
pt: {"title": "ARA 1591 — Mediation Session Planner", "subtitle": "Planeje uma sessão de mediação ou conciliação tema a tema: prioridades, minutos por assunto, pontos sensíveis e lacunas de preparo.", "amount": "Minutos", "disclaimer": "Limites honestos: esta ferramenta só organiza as informações que você fornece. Não é aconselhamento jurídico e não substitui advogado, defensor público, tribunal, mediador, árbitro, órgão de defesa do consumidor, regulador funerário ou de cemitérios, nem qualquer outro profissional qualificado ou órgão oficial. Regras, taxas, direitos e prazos variam por lugar e mudam com o tempo — confirme tudo com a autoridade competente ou um profissional qualificado antes de agir.", "run": "Executar demo", "score": "Pontuação", "total": "Total", "done": "Concluídos", "flagged": "Sinalizados", "overdue": "Atrasados", "items": "Itens", "item": "Item", "status": "Situação", "insights": "Observações", "local": "Somente local · 127.0.0.1", "ready": "Pronto", "todo": "Pendente"},
es: {"title": "ARA 1591 — Mediation Session Planner", "subtitle": "Planifique una sesión de mediación o conciliación tema por tema: prioridades, minutos por asunto, puntos sensibles y lagunas de preparación.", "amount": "Minutos", "disclaimer": "Límites honestos: esta herramienta solo organiza la información que usted proporciona. No es asesoramiento legal y no sustituye a un abogado, defensor público, tribunal, mediador, árbitro, organismo de protección al consumidor, regulador funerario o de cementerios, ni a ningún otro profesional cualificado u organismo oficial. Las reglas, tarifas, derechos y plazos varían según el lugar y cambian con el tiempo: confirme todo con la autoridad competente o un profesional cualificado antes de actuar.", "run": "Ejecutar demo", "score": "Puntuación", "total": "Total", "done": "Completados", "flagged": "Marcados", "overdue": "Vencidos", "items": "Elementos", "item": "Elemento", "status": "Estado", "insights": "Observaciones", "local": "Solo local · 127.0.0.1", "ready": "Listo", "todo": "Pendiente"}
};
let lang = localStorage.getItem("ara1591-lang") || "en"; if(!I18N[lang]) lang="en";
let data=null;
function t(k){return I18N[lang][k]}
function render(){
 document.documentElement.lang = lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 for(const [id,k] of [["title","title"],["subtitle","subtitle"],["run","run"],["local","local"],["itemsH","items"],["thItem","item"],["thAmount","amount"],["thStatus","status"],["insightsH","insights"],["disclaimer","disclaimer"]]) document.getElementById(id).textContent=t(k);
 if(!data) return;
 const cards=[[t("score"),data.score+"/100"],[t("total"),data.total.toFixed(2)+" min"],[t("done"),data.done+"/"+data.items.length],[t("flagged"),data.flagged],[t("overdue"),data.overdue]];
 document.getElementById("cards").innerHTML=cards.map(c=>'<div class="card"><div class="small">'+c[0]+'</div><div class="big">'+c[1]+'</div></div>').join("");
 document.getElementById("rows").innerHTML=data.items.map(i=>"<tr><td>"+i.label+"</td><td>"+i.amount.toFixed(2)+"</td><td>"+(i.done?t("ready"):t("todo"))+(i.flag?" · ⚑":"")+"</td></tr>").join("");
 document.getElementById("insights").innerHTML=data.insights.map(x=>"<li>"+x+"</li>").join("");
}
async function load(){ data=await (await fetch("/api/demo")).json(); render(); }
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1591-lang",lang);render();});
document.getElementById("run").onclick=load; render(); load();
</script></body></html>
"##;

#[derive(Debug, Clone)]
pub struct Item { pub label: String, pub amount: f64, pub weight: f64, pub done: bool, pub flag: bool, pub days: i64, pub group: String }
#[derive(Debug, Clone)]
pub struct Summary { pub score: i64, pub total: f64, pub done: usize, pub flagged: usize, pub overdue: usize, pub items: Vec<Item>, pub insights: Vec<String> }

fn field_str(obj: &str, key: &str) -> String {
    let pat = format!("\"{}\":", key);
    if let Some(i) = obj.find(&pat) {
        let rest = obj[i + pat.len()..].trim_start();
        if let Some(stripped) = rest.strip_prefix('"') {
            if let Some(j) = stripped.find('"') { return stripped[..j].to_string(); }
        }
    }
    String::new()
}
fn field_num(obj: &str, key: &str) -> f64 {
    let pat = format!("\"{}\":", key);
    if let Some(i) = obj.find(&pat) {
        let rest = obj[i + pat.len()..].trim_start();
        let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(rest.len());
        return rest[..end].parse().unwrap_or(0.0);
    }
    0.0
}
fn field_bool(obj: &str, key: &str) -> bool {
    let pat = format!("\"{}\":", key);
    if let Some(i) = obj.find(&pat) {
        return obj[i + pat.len()..].trim_start().starts_with("true");
    }
    false
}
/// Minimal parser for the documented input format (flat item objects).
pub fn parse_items(json: &str) -> Vec<Item> {
    let mut items = Vec::new();
    let start = match json.find("\"items\"") { Some(i) => i, None => return items };
    let mut rest = &json[start..];
    while let Some(open) = rest.find('{') {
        let after = &rest[open..];
        // item objects are flat; the first closing brace ends the object,
        // but the outer object opens first and contains "items" — skip it.
        if after.starts_with("{\"referenceDate\"") || !after.contains("\"label\"") && after.find("\"items\"").map_or(false, |p| p < after.find('}').unwrap_or(usize::MAX)) {
            rest = &after[1..];
            continue;
        }
        let close = match after.find('}') { Some(c) => c, None => break };
        let obj = &after[..=close];
        if obj.contains("\"label\"") {
            items.push(Item {
                label: field_str(obj, "label"),
                amount: field_num(obj, "amount"),
                weight: field_num(obj, "weight"),
                done: field_bool(obj, "done"),
                flag: field_bool(obj, "flag"),
                days: field_num(obj, "days") as i64,
                group: field_str(obj, "group"),
            });
        }
        rest = &after[close + 1..];
    }
    items
}
pub fn analyze(items: Vec<Item>) -> Summary {
    let (mut tw, mut dw, mut total, mut flag_amt) = (0.0, 0.0, 0.0, 0.0);
    let (mut done, mut flagged, mut overdue) = (0usize, 0usize, 0usize);
    let mut insights = Vec::new();
    for it in &items {
        tw += it.weight; total += it.amount;
        if it.done { dw += it.weight; done += 1; }
        if it.flag { flagged += 1; flag_amt += it.amount; }
        if !it.done && it.days < 0 { overdue += 1; }
        if !it.done && it.weight >= 4.0 { insights.push(format!("High-priority gap: {} (not prepared).", it.label)); }
        if !it.done && it.days < 0 { insights.push(format!("Overdue by {} day(s): {}.", -it.days, it.label)); }
    }
    let score = if tw > 0.0 { (100.0 * dw / tw).round() as i64 } else { 0 };
    let share = if total > 0.0 { (100.0 * flag_amt / total).round() as i64 } else { 0 };
    insights.push(format!("Sensitive topic items: {} of {}, {}% of the total min.", flagged, items.len(), share));
    insights.push(if score >= 80 { "Readiness is high; review the flagged items once more before acting." }
        else if score >= 50 { "Partly ready; close the high-priority gaps first." }
        else { "Early stage; work through the highest-weight items first." }.to_string());
    Summary { score, total, done, flagged, overdue, items, insights }
}
pub fn demo_items() -> Vec<Item> { parse_items(DEMO_JSON) }
pub fn demo_text() -> String {
    let items = demo_items();
    let s = analyze(items.clone());
    let mut out = format!("ARA 1591 — Mediation Session Planner (demo, 2026-12-18)\nscore {}/100 · items {} · total {:.2} min · done {}/{} · flagged {} · overdue {}",
        s.score, items.len(), s.total, s.done, items.len(), s.flagged, s.overdue);
    for it in &items {
        out += &format!("\n- {} {:.2} min {}{}", it.label, it.amount,
            if it.done { "position prepared" } else { "not prepared" },
            if it.flag { " · sensitive topic" } else { "" });
    }
    for x in &s.insights { out += &format!("\ninsight: {}", x); }
    out
}
pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.items.iter().map(|i| format!(
        "{{\"label\":\"{}\",\"amount\":{},\"weight\":{},\"done\":{},\"flag\":{},\"days\":{},\"group\":\"{}\"}}",
        i.label, i.amount, i.weight, i.done, i.flag, i.days, i.group)).collect();
    let insights: Vec<String> = s.insights.iter().map(|x| format!("\"{}\"", x)).collect();
    format!("{{\"score\":{},\"total\":{},\"done\":{},\"flagged\":{},\"overdue\":{},\"items\":[{}],\"insights\":[{}]}}",
        s.score, s.total, s.done, s.flagged, s.overdue, items.join(","), insights.join(","))
}
pub fn grafico_svg() -> String {
    let items = demo_items();
    let mx = items.iter().map(|i| i.amount).fold(1.0f64, f64::max);
    let h = 70 + items.len() * 34;
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"920\" height=\"{}\" viewBox=\"0 0 920 {}\"><rect width=\"920\" height=\"{}\" fill=\"#0b0f14\"/><text x=\"16\" y=\"32\" fill=\"#2dd4bf\" font-size=\"20\" font-family=\"sans-serif\">ARA 1591 — Mediation Session Planner (demo)</text>", h, h, h);
    for (idx, it) in items.iter().enumerate() {
        let w = (520.0 * it.amount / mx) as i64;
        let y = 54 + idx * 34;
        out += &format!("<text x=\"16\" y=\"{}\" fill=\"#dbe4ee\" font-size=\"13\" font-family=\"sans-serif\">{}</text><rect x=\"300\" y=\"{}\" width=\"{}\" height=\"18\" rx=\"6\" fill=\"#2dd4bf\"/><text x=\"{}\" y=\"{}\" fill=\"#dbe4ee\" font-size=\"13\" font-family=\"sans-serif\">{:.2}</text>",
            y + 15, it.label, y, w, 308 + w, y + 15, it.amount);
    }
    out + "</svg>\n"
}
