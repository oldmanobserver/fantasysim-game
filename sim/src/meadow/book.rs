//! Offline archive reader. Freeze only dated records. All art is schematic,
//! never a capture of today's village passed off as an earlier generation.
use super::{evidence::Evidence, lineage::Lineage, realms::Realms, City};
use std::collections::BTreeSet;

pub struct Export {
    evidence: Evidence,
    region: Realms,
    ruins: Vec<(u64, String)>,
    honors: Vec<(u64, &'static str)>,
    award: Option<u64>,
    conquest: Option<u64>,
    terms: Vec<(u64, Option<u64>)>,
    dates: Vec<u64>,
    next: usize,
    html: String,
}
fn seen(d: Option<u64>, day: u64) -> bool {
    d.is_some_and(|n| n <= day)
}
// Only animate dated, attributable movements. The regional ledger fixes
// the size and direction of both transfers, but never records the route.
fn movement(r: &Realms, e: &Evidence, day: u64) -> Option<(&'static str, String)> {
    if e.first == Some(day) && e.known(day) {
        return Some((
            "lamp",
            format!(
                "Miner {} lights the Black Tor cut with brass lamp #1",
                Lineage::label(e.miner?)
            ),
        ));
    }
    if r.ruin == Some(day) {
        return Some((
            "exodus",
            "The last 16 residents leave Black Tor for Haven".into(),
        ));
    }
    if r.successor == Some(day) {
        return Some(("return", "12 settlers leave Haven to found New Tor".into()));
    }
    None
}
impl Export {
    /// Sample up to 97 evenly spaced days and preserve all regional transitions.
    pub fn new(city: &City, days: u64) -> Self {
        let last = city.day();
        let first = last.saturating_sub(days.saturating_sub(1)).max(1);
        let w = &city.world;
        let r = &w.realms;
        let e = &w.evidence;
        let mut dates: BTreeSet<_> = (0..=96u128)
            .map(|i| first + (i * u128::from(last - first) / 96) as u64)
            .collect();
        dates.extend(
            [
                r.founded,
                r.ruin,
                r.successor,
                r.visit,
                r.reclaimed,
                e.lost,
                e.displayed,
                e.festival,
                w.creator.award,
                w.archive.conquest,
            ]
            .into_iter()
            .flatten()
            .filter(|d| (first..=last).contains(d)),
        );
        let mut ruins = Vec::new();
        for r in &w.wilds.ruins {
            let place = format!(
                "{} at {}, {}",
                r.former.map_or_else(
                    || if r.cave() {
                        "Drake cave".into()
                    } else {
                        "Ancient ruin".into()
                    },
                    |k| format!("Former {k:?}")
                ),
                r.at % super::SIDE,
                r.at / super::SIDE
            );
            ruins.push((r.founded, format!("{place} entered the frontier register.")));
            if let Some(day) = r.mission.withdrawn {
                ruins.push((
                    day,
                    format!(
                        "{} at {place} ended after evacuation. The bounty covered relief.",
                        r.job.label()
                    ),
                ));
            }
            if let (Some(found), Some(team)) = (r.found, r.company) {
                let name = super::COMPANIES[team as usize];
                ruins.push((
                    found,
                    format!(
                        "{name} discovered the {}. {place}, recorded on day {}.",
                        r.relic(),
                        r.founded
                    ),
                ));
                if let Some(day) = r.returned {
                    if let Some([a, b]) = r.party {
                        ruins.push((
                            day,
                            format!(
                                "{} and {} earned {} crowns each for {} at {place}.",
                                super::VOLUNTEERS[a as usize],
                                super::VOLUNTEERS[b as usize],
                                r.job.pay(),
                                r.job.label()
                            ),
                        ));
                    }
                    ruins.push((
                        day,
                        format!(
                            "{name} brought the {} home from {place}. Research gained {}.",
                            r.relic(),
                            r.reward()
                        ),
                    ));
                }
            }
        }
        dates.extend(
            ruins
                .iter()
                .map(|r| r.0)
                .filter(|d| (first..=last).contains(d)),
        );
        let mut honors: Vec<_> = w.ambitions.honors().chain(w.legacy.honors()).collect();
        honors.sort_unstable();
        dates.extend(
            honors
                .iter()
                .map(|&(day, _)| day)
                .filter(|d| (first..=last).contains(d)),
        );
        let source = w.archive.parent.map_or_else(
            || "Original volume".to_string(),
            |(hash, day)| format!("Fork of {hash:08x} on day {day}"),
        );
        let mut html=format!("{HEAD}<p>Seed {} &middot; {source} &middot; Days {first} to {last}</p>
<p>Observer edition. Each mark is one sampled day. Grey marks are gaps before settlement. Green marks show atlas pages. Gold marks open animated historical reconstructions. Movement and routes are approximate. No filmed motion survives. In full view, Space plays or pauses. Click or press Esc to restore controls.</p><nav aria-label='Dated coverage'>",w.seed);
        for (i, d) in dates.iter().enumerate() {
            let kind = if movement(r, e, *d).is_some() {
                "Scene"
            } else if seen(r.founded, *d) {
                "Reconstruction"
            } else {
                "Gap"
            };
            html.push_str(&format!("<button class='{kind}' aria-label='{kind} day {d}' title='{kind} day {d}' data-i='{i}'></button>"));
        }
        html.push_str("</nav><main>");
        Self {
            evidence: e.clone(),
            region: r.clone(),
            terms: w.lineage.terms.clone(),
            ruins,
            honors,
            award: w.creator.award,
            conquest: w.archive.conquest,
            dates: dates.into_iter().collect(),
            next: 0,
            html,
        }
    }
    pub fn progress(&self) -> String {
        format!("Archive   {} / {} pages", self.next, self.dates.len())
    }
    pub fn step(&mut self) -> bool {
        let Some(&day) = self.dates.get(self.next) else {
            return true;
        };
        let r = &self.region;
        let (place, border) = if seen(r.reclaimed, day) {
            ("Castle reclaimed", 5)
        } else if seen(r.successor, day) {
            ("New Tor rises", 3)
        } else if seen(r.ruin, day) {
            ("Shafts exhausted", 2)
        } else if seen(r.founded, day) {
            ("Tor and Haven", 4)
        } else {
            ("Gap in regional sources", 0)
        };
        let scene = movement(r, &self.evidence, day);
        let title = if scene.is_some() {
            "Historical reconstruction"
        } else if border == 0 {
            "Text only"
        } else {
            "Regional atlas"
        };
        self.html.push_str(&format!(r##"<article data-day="{day}"><h2>Day {day} &middot; {place}</h2>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 360" width="960" height="360" role="img" aria-label="{title} for day {day}">
<rect width="960" height="360" fill="#193833"/>
<text x="38" y="52" fill="#ffe2a2" font-size="28">Day {day}   /   {title}   /   {place}</text>"##));
        if border != 0 {
            let x = 140 + border * 100;
            self.html.push_str(&format!(r##"<path fill="#446352" d="M0 240L170 96L265 190L410 84L610 215L720 110L960 240V360H0Z"/>
<path d="M0 252Q237 220 475 252T960 252" fill="none" stroke="#85c8b6" stroke-width="19"/>
<path d="M{x} 106V298" stroke="#fbd08c" stroke-width="4" stroke-dasharray="6 6"/>
<text x="38" y="330" fill="#fff0d1" font-size="22">Tor   /   Border mark {border}</text>
<text x="755" y="330" fill="#fff0d1" font-size="22">Haven</text>
<g fill="#ffda9e"><path d="M700 232V189L728 165L756 189V232ZM770 232V172L804 148L838 172V232Z"/>"##));
            self.html.push_str(match border{
                2=>r#"<path d="M118 232V207L151 226H188V199L226 213V232Z"/>"#,
                5=>r#"<path d="M103 232V137H122V155H143V137H162V184H216V137H235V155H256V137H275V232Z"/>"#,
                _=>r#"<path d="M119 232V186L146 162L173 186V232ZM196 232V203L217 182L238 203V232Z"/>"#
            });
            self.html.push_str("</g>");
            if seen(self.evidence.displayed, day) {
                self.html.push_str(r##"<g stroke="#f8cb78" stroke-width="6"><circle cx="890" cy="98" r="14" fill="none"/><path fill="#ffedac" d="M865 135L890 110L915 135L905 184H875Z"/></g>"##);
            }
        }
        if let Some((mode, caption)) = scene {
            self.html.push_str(&format!(r##"<g data-motion="{mode}"><text data-label="" x="0" y="0" fill="#ffe2a2" font-size="13" opacity="0">Historical reconstruction · Day {day}</text>"##));
            if mode == "lamp" {
                self.html.push_str(r##"<path fill="#172722" d="M250 236V148L295 110H437V236Z"/><path stroke="#bc905d" stroke-width="10" fill="none" d="M268 236V140H365V236M258 140H375"/>
<g data-actor="" transform="translate(310 230)">
<circle data-light="" cx="21" cy="-17" r="48" opacity=".3" fill="#ffd975"/>
<path stroke="#ffce84" stroke-width="6" d="M-6 0L0 -16L7 0M0 -25L20 -26"/>
<path fill="#ca5730" d="M-8 -10L-6 -32H6L9 -10Z"/>
<circle cy="-37" r="7" fill="#ffe6ac"/><path stroke="#ddb35a" stroke-width="4" d="M-9 -40H11"/>
<rect x="16" y="-24" width="10" height="13" fill="#fff4a1" stroke="#d48929" stroke-width="2"/></g>"##);
            } else {
                self.html.push_str(r##"<g data-actor="" transform="translate(460 268)"><path d="M-54 -9Q-39 18 34 6L54 -9Z" fill="#6b3b29" stroke="#facb85" stroke-width="3"/>
<path stroke="#ffe0a2" stroke-width="3" d="M0 -11V-76"/><path d="M4 -73L38 -22H4Z" fill="#fff0cd"/><path d="M-4 -62L-27 -25H-4Z" fill="#df8351"/>"##);
                for i in 0..if mode == "exodus" { 16 } else { 12 } {
                    self.html.push_str(&format!(
                        r##"<circle cx="{}" cy="{}" r="3" fill="#ffdb86"/>"##,
                        i % 8 * 10 - 35,
                        -13 - i / 8 * 7
                    ));
                }
                self.html.push_str("</g>");
            }
            self.html.push_str(&format!(r##"<rect y="299" width="960" height="61" fill="#193833"/><text x="38" y="338" font-size="24" fill="#ffe2a2">{caption}</text></g></svg><p>{caption}. Positions, travel and timing are illustrative.</p>"##));
        } else {
            self.html.push_str("</svg>");
        }
        let leader = self
            .terms
            .partition_point(|(d, _)| *d <= day)
            .checked_sub(1)
            .and_then(|i| self.terms[i].1);
        if let Some(id) = leader {
            self.html.push_str(&format!(
                "<p>Office register &middot; {}</p>",
                Lineage::label(id)
            ));
        }
        for (_, event) in self.ruins.iter().filter(|r| r.0 == day) {
            self.html.push_str(&format!("<p>{event}</p>"));
        }
        for &(at, title) in self.honors.iter().take_while(|(at, _)| *at <= day) {
            self.html.push_str(&format!(
                "<p>Day {at} &middot; Civic honor &middot; {title}</p>"
            ));
        }
        if let Some(d) = self.award.filter(|&at| at <= day) {
            self.html.push_str(&format!("<p>Day {d} &middot; The Last Ferry. Both banks kept their food supplies. The ferrymen earned their title.</p>"));
        }
        if let Some(d) = self.conquest.filter(|&at| at <= day) {
            self.html.push_str(&format!(
                "<p>Day {d} &middot; A conquest replaced the governor.</p>"
            ));
        }
        let count = r.treaties.partition_point(|t| t.day <= day);
        if count > 0 {
            let t = &r.treaties[count - 1];
            self.html.push_str(&format!(
                "<p>Day {} &middot; {} charter signed by governors {} and {}</p>",
                t.day,
                if t.aid { "Relief" } else { "Trade" },
                t.signers[0],
                t.signers[1]
            ));
        }
        self.html.push_str("<ul>");
        for line in self.evidence.lines(day) {
            let safe = line
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            self.html.push_str(&format!("<li>{safe}</li>"));
        }
        self.html.push_str("</ul></article>");
        self.next += 1;
        self.next == self.dates.len()
    }
    pub fn finish(mut self) -> Result<Vec<u8>, String> {
        if self.next != self.dates.len()
            || self.next == 0
            || !self.dates.windows(2).all(|d| d[0] < d[1])
            || self.html.matches("</article>").count() != self.next
            || self.html.matches("</svg>").count() != self.next
            || !self.evidence.valid(self.dates[self.next - 1])
            || !self.region.valid(self.dates[self.next - 1])
        {
            return Err("Incomplete or invalid historical coverage".into());
        }
        self.html.push_str(TAIL);
        Ok(self.html.into_bytes())
    }
}
const HEAD: &str = r##"<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Tor and Haven | Alder Vale</title>
<style>
body{background:#fff5db;color:#193833;font:18px/1.45 Georgia,serif;max-width:960px;margin:auto;padding:2vw}svg{width:100%;height:auto}
button,select{max-width:100%;padding:.6em .8em;background:#193833;color:#fff5db;font:inherit;border:none;cursor:pointer;border-radius:.25em}
nav{display:flex;gap:1px;margin:16px 0}nav button{flex:1;padding:0;height:28px;min-width:0;border-radius:0}
.Scene{background:#c48b28;min-width:8px}.Gap{background:#757575}.Reconstruction{background:#307663}button[aria-current=true]{background:#a84410}button:focus-visible{outline:3px solid #a84410}
ul{columns:2;column-gap:2em}li{break-inside:avoid}article{break-before:page}h1,h2{font-weight:normal}h1{margin:0}input{width:100%}
@media screen {
body.theater{background:#193833;overflow:hidden}
body.theater>*:not(main),body.theater article>*:not(svg){display:none}
body.theater svg{position:fixed;inset:0;width:100vw;height:100vh;cursor:pointer}
}
@media (max-height:850px){body{font-size:16px;padding:8px}h1{font-size:24px}nav{margin:5px 0}h2,p{margin:5px 0}button,select{padding:.3em .5em}}
@media(max-width:600px){ul{columns:1}}@media print{header,nav{display:none}article[hidden]{display:block}}
</style><h1>Tor and Haven</h1>
<header hidden><button id="play">Play</button> <label>Speed <select id="rate"><option value="1200">Slow</option><option value="550" selected>Normal</option><option value="240">Fast</option></select></label>
<button id="film" hidden>Save WebM</button> <button id="theater">Hide controls</button> <output id="message"></output>
<input aria-label="Select a page" id="page" type="range" min="0" value="0">
<label id="jump" hidden>Historical reconstruction <select id="events"><option value="">Choose an event</option></select></label>
<div id="scene" hidden><label>Scene position <input type="range" id="frame" min="0" max="100" value="0"></label>
<button id="focus">Follow</button> <button id="restart">Replay scene</button></div></header>"##;

const TAIL: &str = r##"</main><footer>Sources &middot; Regional annals, deed register, treaty rolls and the lamp archive. Border marks show territory scores. Positions and silhouettes are illustrative.</footer>
<script>
'use strict';
const all=q=>Array.from(document.querySelectorAll(q)), one=q=>document.querySelector(q);
const pages=all('article'),marks=all('nav button'),seek=one('#page'),play=one('#play'),rate=one('#rate'),film=one('#film'),msg=one('#message');
const frame=one('#frame'),scene=one('#scene'),focusButton=one('#focus');
let timer,run=0,follow=false,solo=false;
const events=one('#events');
pages.forEach((p,i)=>{
 const caption=p.querySelector('[data-motion] text:last-child');
 if(caption){one('#jump').hidden=false;events.add(new Option('Day '+p.dataset.day+' · '+caption.textContent,i))}
});
events.onchange=()=>{if(events.value!==''){stop();show(Number(events.value))}};
const moving=i=>pages[i].querySelector('[data-motion]');
function pose(i,value){
 const group=moving(i);if(!group)return;
 frame.value=value;
 const t=value/100,mode=group.dataset.motion,lamp=mode==='lamp';
 const u=mode==='return'?1-t:t;
 const x=lamp?170+140*Math.min(1,t*1.3):180+600*u;
 const y=lamp?231-Math.abs(Math.sin(Math.min(1,t*1.3)*8*Math.PI))*3:252+16*Math.sin((x-475)*Math.PI/475);
 const actor=group.querySelector('[data-actor]');
 actor.setAttribute('transform','translate('+x+' '+y+') scale('+(mode==='return'?-1:1)+' 1)');
 if(lamp)group.querySelector('[data-light]').setAttribute('r',10+Math.max(0,t-.7)*155);
 const offset=Math.max(0,Math.min(420,x-270));
 const label=group.querySelector('[data-label]');
 label.setAttribute('opacity',follow?'1':'0');label.setAttribute('x',offset+12);label.setAttribute('y',106);
 pages[i].querySelector('svg').setAttribute('viewBox',follow?[offset,86,540,202.5].join(' '):'0 0 960 360');
}
function show(i){
 pages.forEach((p,n)=>{p.hidden=n!==i;marks[n].setAttribute('aria-current',String(i===n))});
 seek.value=i;msg.textContent=(i+1)+' / '+pages.length;
 scene.hidden=!moving(i);events.value=scene.hidden?"":String(i);pose(i,0);
}
function stop(){solo=false;run++;clearTimeout(timer);timer=null;play.textContent='Play'}
function next(){
 const i=Number(seek.value);
 if(moving(i)&&Number(frame.value)<100){pose(i,Number(frame.value)+1)}
 else if(solo||i===pages.length-1){stop();return}
 else show(i+1);
 schedule()
}
function schedule(){
 const i=Number(seek.value);
 timer=setTimeout(next,Number(rate.value)*(moving(i)&&Number(frame.value)<100 ? .08 : 1));
 play.textContent='Pause'
}
play.onclick=()=>{
 if(timer){stop();return}
 stop();
 const i=Number(seek.value);
 if(i===pages.length-1&&(!moving(i)||Number(frame.value)===100))show(0);
 schedule()
};
frame.oninput=()=>{stop();pose(Number(seek.value),Number(frame.value))};
focusButton.onclick=()=>{
 stop();follow=!follow;focusButton.textContent=follow?'Overview':'Follow';
 pose(Number(seek.value),Number(frame.value))
};
one('#restart').onclick=()=>{stop();solo=true;pose(Number(seek.value),0);schedule()};
seek.max=pages.length-1;seek.oninput=()=>{stop();show(Number(seek.value))};
marks.forEach((m,i)=>m.onclick=()=>{stop();show(i)});
one('#theater').onclick=()=>document.body.classList.add('theater');
one('main').onclick=()=>document.body.classList.remove('theater');
document.addEventListener('keydown',e=>{
 if(!document.body.classList.contains('theater'))return;
 if(e.key==='Escape')document.body.classList.remove('theater');
 if(e.code==='Space'){e.preventDefault();play.click()}
});
one('header').hidden=false;show(0);
const canvas=document.createElement('canvas');canvas.width=960;canvas.height=360;
if(canvas.captureStream && window.MediaRecorder && MediaRecorder.isTypeSupported('video/webm'))film.hidden=false;
film.onclick=async()=>{
 if(film.textContent==='Cancel video'){stop();return}
 stop();const id=run,chunks=[];let recorder,stream;
 film.textContent='Cancel video';
 try{
  const ctx=canvas.getContext('2d');
  stream=canvas.captureStream(24);
  recorder=new MediaRecorder(stream,{mimeType:'video/webm'});
  recorder.ondataavailable=e=>{if(e.data.size)chunks.push(e.data)};
  const done=new Promise(resolve=>recorder.onstop=resolve);
  for(let i=0;i<pages.length;i++){
   show(i);
   const count=moving(i)?50:1;
   for(let n=0;n<count;n++){
    pose(i,Math.round(n*100/Math.max(1,count-1)));
    const image=new Image();
    image.src='data:image/svg+xml;charset=utf-8,'+encodeURIComponent(new XMLSerializer().serializeToString(pages[i].querySelector('svg')));
    await image.decode();if(run!==id)return;
    if(i===0&&n===0)recorder.start();
    ctx.drawImage(image,0,0);
    await new Promise(resolve=>setTimeout(resolve,Number(rate.value)*(count===1?1:8/count)));
    if(run!==id)return;
   }
  }
  recorder.stop();await done;if(run!==id)return;
  const file=new Blob(chunks,{type:'video/webm'});if(!file.size)throw Error();
  const link=document.createElement('a');link.href=URL.createObjectURL(file);link.download='Tor-and-Haven.webm';link.click();
  setTimeout(()=>URL.revokeObjectURL(link.href),30000)
 }catch{msg.textContent='Video unavailable. Use Play.'}
 finally{
  if(recorder && recorder.state==='recording')recorder.stop();
  if(stream)stream.getTracks().forEach(t=>t.stop());
  film.textContent='Save WebM'
 }
};
</script></html>"##;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_does_not_change_the_city() {
        let mut c = City::new(1, [30; 5]);
        c.project(1000, None);
        let before = c.encode().unwrap();
        let mut draft = Export::new(&c, 365);
        assert!(!draft.step());
        assert!(draft.finish().is_err());
        assert_eq!(before, c.encode().unwrap());
        let mut one = Export::new(&c, 1);
        assert!(one.step() && one.step());
        let page = String::from_utf8(one.finish().unwrap()).unwrap();
        assert_eq!(page.matches("</article>").count(), 1);
        assert!(page.contains("Gap in regional sources"));
    }
    #[test]
    fn reconstruction_has_no_future_custodian() {
        let mut c = crate::meadow::layered_town(42, [30; 5]).unwrap();
        c.project(3650, None);
        let mut book = Export::new(&c, 3651);
        while !book.step() {}
        let text = String::from_utf8(book.finish().unwrap()).unwrap();
        let (first, rest) = text.split_once("</article>").unwrap();
        assert!(!first.contains("Museum"));
        assert!(rest.contains("Museum holds it in trust"));
        assert!(rest.contains("Reconstruction"));
        assert!(text.ends_with("</html>"));
    }
    #[test]
    fn funded_scenes_are_dated_and_read_only() {
        let mut c = crate::meadow::layered_town(42, [30; 5]).unwrap();
        c.project(3650, None);
        assert!(!c.world.finance.unlimited && c.valid_finance());
        let before = c.encode().unwrap();
        let mut book = Export::new(&c, c.day());
        while !book.step() {}
        let html = String::from_utf8(book.finish().unwrap()).unwrap();
        assert_eq!(before, c.encode().unwrap());
        for (at, mode) in [
            (c.world.evidence.first, "lamp"),
            (c.world.realms.ruin, "exodus"),
            (c.world.realms.successor, "return"),
        ] {
            let day = at.unwrap();
            let tag = format!(r#"data-motion="{mode}""#);
            let marker = format!(r#"<article data-day="{day}">"#);
            let (earlier, rest) = html.split_once(&marker).unwrap();
            let (page, later) = rest.split_once("</article>").unwrap();
            assert!(page.contains(&tag) && page.contains("Historical reconstruction"));
            assert!(!earlier.contains(&tag) && !later.contains(&tag));
        }
        let mut lost = c.world.evidence.clone();
        lost.lost = lost.first;
        assert!(movement(&c.world.realms, &lost, lost.first.unwrap()).is_none());
    }
    #[test]
    fn books_date_legacy_honors() {
        let c = crate::meadow::legacy::legacy_trial().unwrap();
        let mut book = Export::new(&c, c.day());
        while !book.step() {}
        let html = String::from_utf8(book.finish().unwrap()).unwrap();
        let (first, rest) = html.split_once("</article>").unwrap();
        for (day, title) in c.world.legacy.honors() {
            let honor = format!("Day {day} &middot; Civic honor &middot; {title}");
            assert!(!first.contains(&honor));
            assert!(rest.contains(&honor));
        }
    }
}
