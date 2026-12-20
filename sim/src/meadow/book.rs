//! Offline archive reader. Freeze only dated records. All art is schematic,
//! never a capture of today's village passed off as an earlier generation.
use super::{evidence::Evidence, lineage::Lineage, realms::Realms, City};
use std::collections::BTreeSet;

pub struct Export {
    evidence: Evidence,
    region: Realms,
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
<p>Observer edition. Each mark is one sampled day. Grey marks are gaps before settlement. Green marks are reconstructions from written sources. No filmed motion survives.</p><nav aria-label='Dated coverage'>",w.seed);
        for (i, d) in dates.iter().enumerate() {
            let kind = if seen(r.founded, *d) {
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
        let title = if border == 0 {
            "Text only"
        } else {
            "Reconstruction"
        };
        self.html.push_str(&format!(r##"<article data-day="{day}"><h2>Day {day} &middot; {place}</h2>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 360" width="960" height="360" role="img" aria-label="{title} for day {day}">
<rect width="960" height="360" fill="#193833"/>
<text x="38" y="52" fill="#ffe2a2" font-size="28">Day {day}   /   {title}   /   {place}</text>"##));
        if border != 0 {
            let x = 140 + border * 100;
            self.html.push_str(&format!(r##"<path fill="#446352" d="M0 240L170 96L265 190L410 84L610 215L720 110L960 240V360H0Z"/>
<path d="M0 280Q220 212 475 280T960 250" fill="none" stroke="#85c8b6" stroke-width="19"/>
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
        self.html.push_str("</svg>");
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
button,select{padding:.6em .8em;background:#193833;color:#fff5db;font:inherit;border:none;cursor:pointer;border-radius:.25em}
nav{display:flex;gap:1px;margin:16px 0}nav button{flex:1;padding:0;height:28px;min-width:0;border-radius:0}
.Gap{background:#757575}.Reconstruction{background:#307663}button[aria-current=true]{background:#a84410}button:focus-visible{outline:3px solid #a84410}
ul{columns:2;column-gap:2em}li{break-inside:avoid}article{break-before:page}h1,h2{font-weight:normal}h1{margin:0}input{width:100%}
@media(max-width:600px){ul{columns:1}}@media print{header,nav{display:none}article[hidden]{display:block}}
</style><h1>Tor and Haven</h1>
<header hidden><button id="play">Play</button> <label>Speed <select id="rate"><option value="1200">Slow</option><option value="550" selected>Normal</option><option value="240">Fast</option></select></label>
<button id="film" hidden>Save WebM</button> <output id="message"></output>
<input aria-label="Select a page" id="page" type="range" min="0" value="0"></header>"##;

const TAIL: &str = r##"</main><footer>Sources &middot; Regional annals, deed register, treaty rolls and the lamp archive. Border marks show territory scores. Positions and silhouettes are illustrative.</footer>
<script>
'use strict';
const all=q=>Array.from(document.querySelectorAll(q)), one=q=>document.querySelector(q);
const pages=all('article'),marks=all('nav button'),seek=one('#page'),play=one('#play'),rate=one('#rate'),film=one('#film'),msg=one('#message');
let timer,run=0;
function show(i){
 pages.forEach((p,n)=>{p.hidden=n!==i;marks[n].setAttribute('aria-current',String(i===n))});
 seek.value=i;msg.textContent=(i+1)+' / '+pages.length;
}
function stop(){run++;clearTimeout(timer);timer=null;play.textContent='Play'}
function next(){
 const i=Number(seek.value)+1;
 if(i===pages.length){stop();return}
 show(i);timer=setTimeout(next,Number(rate.value))
}
play.onclick=()=>{
 if(timer){stop();return}
 if(Number(seek.value)===pages.length-1)show(0);
 play.textContent='Pause';timer=setTimeout(next,Number(rate.value))
};
seek.max=pages.length-1;seek.oninput=()=>{stop();show(Number(seek.value))};
marks.forEach((m,i)=>m.onclick=()=>{stop();show(i)});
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
   const image=new Image();
   image.src='data:image/svg+xml;charset=utf-8,'+encodeURIComponent(new XMLSerializer().serializeToString(pages[i].querySelector('svg')));
   await image.decode();if(run!==id)return;
   if(i===0)recorder.start();
   show(i);ctx.drawImage(image,0,0);
   await new Promise(resolve=>setTimeout(resolve,Number(rate.value)));
   if(run!==id)return;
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
