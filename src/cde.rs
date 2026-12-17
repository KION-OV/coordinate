//! KIONOV.cde, Zweck Fachprüfung. Persönliche Schlüssel bleiben in der Sitzung.
use super::*;
use std::time::Duration;
#[derive(Clone, Default)]
pub(super) struct Access {
    url: String,
    key: String,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub(super) struct Source {
    service: String,
    project: usize,
    sheet: usize,
    number: String,
    id: usize,
    label: String,
    file: String,
    digest: String,
    source: Option<crate::plan::Bezug>,
}
#[derive(Deserialize, Clone)]
struct Register {
    id: usize,
    name: String,
    wer: String,
    rolle: usize,
    version: usize,
    blaetter: Vec<Sheet>,
    quelle: Option<crate::plan::Bezug>,
}
#[derive(Deserialize, Clone)]
struct Sheet {
    id: usize,
    nr: String,
    gilt: Option<usize>,
    rev: Vec<Revision>,
}
#[derive(Deserialize, Clone)]
struct Revision {
    id: usize,
    label: String,
    datei: String,
    hash: String,
    quelle: Option<crate::plan::Bezug>,
}
impl Register {
    fn check(&self, p: &Plan) -> R<()> {
        if self.wer.trim().is_empty()
            || self
                .quelle
                .as_ref()
                .is_some_and(|q| q.beispiel || q.projekt_id != p.bezug.projekt_id)
        {
            return Err("CDE und PLAN gehören nicht zum selben Projekt.".into());
        }
        Ok(())
    }
    fn rows(&self, a: &Access) -> Vec<(Source, bool)> {
        self.blaetter
            .iter()
            .flat_map(|b| {
                b.rev.iter().map(move |r| {
                    (
                        Source {
                            service: a.url.clone(),
                            project: self.id,
                            sheet: b.id,
                            number: b.nr.clone(),
                            id: r.id,
                            label: r.label.clone(),
                            file: r.datei.clone(),
                            digest: r.hash.clone(),
                            source: r.quelle.clone(),
                        },
                        b.gilt == Some(r.id),
                    )
                })
            })
            .collect()
    }
}
impl Access {
    fn api(&self, body: Value) -> R<Value> {
        let host = self
            .url
            .strip_prefix("https://")
            .or_else(|| {
                self.url
                    .strip_prefix("http://")
                    .filter(|h| h.split(':').next() == Some("127.0.0.1"))
            })
            .ok_or("HTTPS oder http://127.0.0.1:Port erforderlich")?;
        if host.is_empty()
            || !host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-:".contains(&b))
            || self.key.len() < 32
            || !self.key.bytes().all(|c| c.is_ascii_graphic())
        {
            return Err("Adresse und persönlichen Schlüssel prüfen.".into());
        }
        use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .tls_config(
                TlsConfig::builder()
                    .provider(TlsProvider::NativeTls)
                    .root_certs(RootCerts::PlatformVerifier)
                    .build(),
            )
            .proxy(None)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(90)))
            .build()
            .into();
        let mut response=agent.post(format!("{}/api",self.url)).header("Authorization",format!("Bearer {}",self.key)).header("Content-Type","application/json").send(serde_json::to_vec(&body).map_err(|e|e.to_string())?.as_slice()).map_err(|_|"CDE-Zugriff fehlgeschlagen. Dienst, Rechte, Version und persönliche Anmeldung prüfen.")?;
        if response.status() != 200 {
            return Err("CDE-Aufruf nicht bestätigt".into());
        }
        let b = response
            .body_mut()
            .with_config()
            .limit(72 << 20)
            .read_to_vec()
            .map_err(|_| "CDE-Antwort zu groß oder unvollständig")?;
        serde_json::from_slice(&b).map_err(|_| "Unlesbare CDE-Antwort".into())
    }
    fn register(&self, id: usize, p: &Plan) -> R<Register> {
        let reg: Register = serde_json::from_value(self.api(json!({"op":"sicht","id":id,"z":1}))?)
            .map_err(|_| "Projektansicht nicht verfügbar")?;
        if reg.id != id {
            return Err("CDE-Projekt stimmt nicht überein".into());
        }
        reg.check(p)?;
        Ok(reg)
    }
    fn verify(&self, r: &Source, p: &Plan, model: bool) -> R<()> {
        if self.url != r.service {
            return Err("Persönlichen Zugang zum zugehörigen CDE-Dienst herstellen.".into());
        }
        let reg = self.register(r.project, p)?;
        if !reg
            .rows(self)
            .iter()
            .any(|(s, current)| s == r && (!model || *current))
        {
            return Err("CDE-Revision entzogen, geändert oder nicht mehr gültig.".into());
        }
        if r.source
            .as_ref()
            .is_some_and(|q| q.beispiel || q.projekt_id != p.bezug.projekt_id)
        {
            return Err("Fremde PLAN-Quelle".into());
        }
        Ok(())
    }
    fn get(&self, r: &Source, p: &Plan, model: bool) -> R<Vec<u8>> {
        self.verify(r, p, model)?;
        let mut v = self.api(json!({"op":"datei","id":r.project,"z":1,"j":r.id}))?;
        let raw = v
            .as_object_mut()
            .and_then(|o| o.remove("bytes"))
            .ok_or("CDE-Datei fehlt")?;
        let hex = raw.as_str().ok_or("CDE-Datenformat unbekannt")?;
        if v != json!({"datei":r.file,"hash":r.digest,"revision":r.label,"plan":r.number,"quelle":r.source})
            || hex.len() > 64 << 20
            || hex.len() % 2 != 0
            || !hex.is_ascii()
        {
            return Err("CDE-Original und gewählter Stand weichen ab".into());
        }
        let bytes = (0..hex.len())
            .step_by(2)
            .map(|i| {
                u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| "Ungültige CDE-Datei".to_owned())
            })
            .collect::<R<Vec<_>>>()?;
        if hash(&bytes) != r.digest {
            return Err("CDE-Prüfwert falsch".into());
        }
        Ok(bytes)
    }
}
struct Outgoing {
    hit: usize,
    guid: String,
    revision: String,
    sheet: usize,
    project: usize,
    version: usize,
    who: String,
    bytes: Vec<u8>,
    base: Stand,
}
#[derive(Default)]
pub(super) struct Session {
    access: Access,
    projects: Vec<(usize, String)>,
    reg: Option<Register>,
    out: Option<Outgoing>,
    revision: String,
    lookup: String,
    notice: String,
}
impl Session {
    pub(super) fn access(&self) -> Access {
        self.access.clone()
    }
    fn reset(&mut self) {
        self.reg = None;
        self.out = None;
        self.projects.clear();
        self.notice.clear()
    }
}
impl Stand {
    pub(super) fn cde_check(&self, p: &Plan, v: &View) -> R<()> {
        for source in self.remote.iter().flatten() {
            v.cde.access.verify(source, p, true)?
        }
        Ok(())
    }
    pub(super) fn cde_panel(&mut self, ui: &mut Ui, p: &Plan, v: &mut View) -> R<()> {
        let access = &mut v.cde;
        let mut clear = false;
        ui.horizontal_wrapped(|ui| {
            clear |= ui
                .add(
                    TextEdit::singleline(&mut access.access.url)
                        .desired_width(240.)
                        .hint_text("https://… oder http://127.0.0.1:8971"),
                )
                .changed();
            clear |= ui
                .add(
                    TextEdit::singleline(&mut access.access.key)
                        .desired_width(170.)
                        .password(true)
                        .hint_text("Persönlicher Schlüssel"),
                )
                .changed();
            if ui.button("Abmelden").clicked() {
                *access = Session::default();
                clear = true
            }
        });
        if clear {
            access.reset();
            v.ai = Default::default();
            v.author.clear();
            v.reply.clear();
            v.preview = None;
            v.registration = None;
        }
        if ui.button("Projekte abrufen").clicked() {
            access.reset();
            access.projects = serde_json::from_value(
                access.access.api(json!({"op":"liste"}))?["projekte"].clone(),
            )
            .map_err(|_| "Projektliste nicht verfügbar")?
        }
        ui.horizontal_wrapped(|ui| -> R<()> {
            for (id, name) in &access.projects {
                if ui.button(name).clicked() {
                    access.out = None;
                    access.reg = None;
                    access.reg = Some(access.access.register(*id, p)?);
                }
            }
            Ok(())
        })
        .inner?;
        let Some(reg) = access.reg.clone() else {
            return Ok(());
        };
        ui.label(format!(
            "{} · {} · Fachprüfung · Register {}",
            reg.name, reg.wer, reg.version
        ));
        if reg.quelle.is_none() {
            ui.label("Der Dienst zeigt keine Projektquelle. Vor einer Lieferung die Projektzuordnung persönlich prüfen.");
        }
        ui.add(TextEdit::singleline(&mut access.lookup).hint_text("Blatt oder Datei"));
        let mut incoming = None;
        ScrollArea::vertical().id_salt("cde-dateien").max_height(240.).show(ui,|ui|{
 for (r,active) in reg.rows(&access.access){
 let name=format!("{} · {} · {}",r.number,r.label,r.file);
 if !name.to_lowercase().contains(&access.lookup.to_lowercase()){continue}
 let ext=Path::new(&r.file).extension().unwrap_or_default().to_string_lossy().to_lowercase();
 if !matches!(ext.as_str(),"ifc"|"ifczip"|"bcf"|"bcfzip"){continue}
 ui.horizontal_wrapped(|ui|{
 ui.label(&name).on_hover_text(&r.digest);
 if ext.starts_with("ifc"){
 if active{for i in 0..2{
 if ui.button(format!("Als Modell {}",i+1)).clicked(){
 if self.remote[1-i].as_ref().is_some_and(|s|s.project!=r.project||s.service!=r.service){access.notice="Zuerst die Verknüpfung zum anderen CDE-Projekt lösen.".into();continue}
 self.form.link(i,&r.number,&r.label,&r.file);self.remote[i]=Some(r.clone());v.paths[i].clear();self.pending_update();
 }
 }}else{ui.label("kein gültiger Fachstand");}
 }else if ui.button("Antwort lesen").clicked(){incoming=Some(r)}
 });
 }
 });
        if let Some(r) = incoming {
            let data = access.access.get(&r, p, false)?;
            let n = self.accept_bcf(&data)?;
            access.notice = format!("{} · {n} neue Kommentare", r.label)
        }
        if !access.notice.is_empty() {
            ui.label(&access.notice);
        }
        if reg.rolle > 1
            || self.run.is_none()
            || self
                .remote
                .iter()
                .flatten()
                .any(|r| r.project != reg.id || r.service != access.access.url)
        {
            return Ok(());
        }
        let Some(q) = self.issues.get(self.selected).filter(|q| q.active()) else {
            return Ok(());
        };
        ui.separator();
        ui.label("BCF als neue Fachlieferung vorbereiten");
        ui.add(TextEdit::singleline(&mut access.revision).hint_text("Neue Revision"));
        let mut target = None;
        ui.horizontal_wrapped(|ui| {
            for b in &reg.blaetter {
                if ui.button(format!("{} · Vorschau", b.nr)).clicked() {
                    target = Some(b.id)
                }
            }
        });
        if let Some(sheet) = target {
            if access.revision.trim().is_empty() {
                return Err("Revisionsbezeichnung fehlt.".into());
            }
            let hit = &q.hits[v.hit.min(q.hits.len() - 1)];
            let bytes = bcf::export(
                q,
                hit,
                &format!(
                    "{} · {} · {}",
                    p.bezug.projekt_id,
                    p.bezug.revision,
                    hit.measurement()
                ),
            )
            .map_err(|e| e.to_string())?;
            if bytes.len() > 32 << 20 {
                return Err("BCF übersteigt 32 MiB.".into());
            }
            access.out = Some(Outgoing {
                hit: v.hit,
                guid: q.guid.clone(),
                revision: access.revision.clone(),
                sheet,
                project: reg.id,
                version: reg.version,
                who: reg.wer.clone(),
                bytes,
                base: self.clone(),
            })
        }
        let Some(out) = access.out.as_ref() else {
            return Ok(());
        };
        let nr = &reg
            .blaetter
            .iter()
            .find(|b| b.id == out.sheet)
            .ok_or("Blatt entzogen")?
            .nr;
        ui.label(format!("{} → {} / {} · {} · {} Bytes · {}\n{}\n{}\n{}\nNur als Eingang. Keine Freigabe oder Veröffentlichung.",out.who,reg.name,nr,out.revision,out.bytes.len(),hash(&out.bytes),q.title,q.note,q.owner));
        if ui.button("Vorschau verwerfen").clicked() {
            access.out = None;
            return Ok(());
        }
        if ui.button("BCF jetzt in CDE einstellen").clicked() {
            let out = access.out.take().unwrap();
            if &out.base != self || out.hit != v.hit || out.revision != access.revision {
                return Err("Vorschau veraltet".into());
            }
            let a = access.access.clone();
            self.current(p, v)?;
            let latest = a.register(out.project, p)?;
            if latest.version != out.version || latest.wer != out.who || latest.rolle > 1 {
                return Err("CDE-Stand oder Berechtigung geändert".into());
            }
            let digest = hash(&out.bytes);
            let reply=a.api(json!({"op":"upload","id":out.project,"z":1,"i":out.sheet,"version":out.version,"datei":format!("{}.bcf",out.guid),"label":out.revision,"bytes":hex(&out.bytes)}))?;
            let check = a.register(out.project, p)?;
            if !check
                .rows(&a)
                .iter()
                .any(|(r, _)| r.sheet == out.sheet && r.digest == digest && reply["id"] == r.id)
            {
                return Err(
                    "Lieferung nicht durch Rücklesen bestätigt. Vor Wiederholung Register prüfen."
                        .into(),
                );
            }
            v.cde.reg = Some(check);
            v.cde.notice = format!("Eingang bestätigt · {digest}. Keine Publikation.");
            self.issues[self.selected].log.push(format!(
                "CDE-Eingang · {} · {} · {digest}",
                out.who, out.revision
            ));
        }
        Ok(())
    }
}
fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(s, "{b:02x}");
    }
    s
}
impl View {
    pub(super) fn cde_bytes(&self, r: &Source, p: &Plan) -> R<Vec<u8>> {
        self.cde.access.get(r, p, true)
    }
    pub(super) fn set_access(&mut self, a: Access) {
        self.cde.access = a
    }
}
impl Source {
    pub(super) fn title(&self) -> String {
        format!(
            "CDE {} · {} · {} · {}",
            self.service, self.number, self.label, self.file
        )
    }
    pub(super) fn name(&self) -> &str {
        &self.file
    }
    pub(super) fn matches(&self, n: &str, r: &str) -> bool {
        self.number == n && self.label == r
    }
}

impl Stand {
    pub fn visible(&self, v: &View) -> bool {
        if !self.direct || self.pending {
            return true;
        }
        self.remote.iter().flatten().all(|r| {
            let Some(reg) = v.cde.reg.as_ref() else {
                return false;
            };
            reg.id == r.project
                && v.cde.access.url == r.service
                && reg
                    .rows(&v.cde.access)
                    .iter()
                    .any(|(s, current)| *current && s == r)
        })
    }
}
#[cfg(test)]
#[test]
fn fachpruefung_mit_benutzerwechsel() -> R<()> {
    use std::{
        hash::BuildHasher,
        net::TcpListener,
        process::{Child, Command, Stdio},
    };
    let Some(exe) = std::env::var_os("COORDINATE_CDE_TEST_EXE") else {
        return Ok(());
    };
    struct Service(Child, std::path::PathBuf);
    impl Drop for Service {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
            let _ = fs::remove_file(&self.1);
        }
    }
    let addr = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let key: String = (0..4)
        .map(|i| {
            format!(
                "{:016x}",
                std::collections::hash_map::RandomState::new().hash_one(i)
            )
        })
        .collect();
    let db = std::env::temp_dir().join(format!(
        "coordinate-cde-{}-{}.sqlite",
        std::process::id(),
        addr.port()
    ));
    assert!(!db.exists());
    let mut cmd = Command::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let child = cmd
        .arg("--serve")
        .arg(&db)
        .env_remove("CDE_HOSTED")
        .env_remove("CDE_ADMIN_FILE")
        .env("CDE_ADMIN_KEY", &key)
        .env("CDE_PORT", addr.port().to_string())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut service = Service(child, db);
    use std::io::BufRead;
    let mut startup = String::new();
    std::io::BufReader::new(service.0.stdout.take().unwrap())
        .read_line(&mut startup)
        .unwrap();
    assert!(startup.contains(&addr.to_string()));
    let a = Access {
        url: format!("http://{addr}"),
        key,
    };
    let p = Plan::beispiel();
    let id = a.api(json!({"op":"neu","name":"Lokale Testkoordination"}))?["id"]
        .as_u64()
        .unwrap() as usize;
    let call = |user: &Access, mut req: Value| -> R<Value> {
        let reg = user.register(id, &p)?;
        req["version"] = json!(reg.version);
        req["id"] = json!(id);
        req["z"] = json!(1);
        user.api(req)
    };
    call(
        &a,
        json!({"op":"blatt","nr":"BCF-1","ordner":"Koordination"}),
    )?;
    call(&a, json!({"op":"person","name":"Fachplanung","rolle":1}))?;
    let user = Access {
        url: a.url.clone(),
        key: call(&a, json!({"op":"key","f":1}))?["key"]
            .as_str()
            .unwrap()
            .into(),
    };
    call(
        &a,
        json!({"op":"recht","f":1,"ordner":"Koordination","pruefen":true}),
    )?;
    let mut s = Stand::default();
    s.demo(&p, 0)?;
    for m in &mut s.models {
        m.confirmed = true
    }
    s.run_checks(&p)?;
    s.propose();
    let q = &s.issues[0];
    let bytes = bcf::export(q, &q.hits[0], "synthetisch").unwrap();
    call(
        &a,
        json!({"op":"upload","i":0,"datei":"test.bcf","label":"A","bytes":hex(&bytes)}),
    )?;
    let r = user.register(id, &p)?.rows(&user)[0].0.clone();
    assert_eq!(user.get(&r, &p, false)?, bytes);
    let mut answer = q.clone();
    answer.note = "Rückmeldung der Fachplanung".into();
    let reply = bcf::export(&answer, &answer.hits[0], "synthetisch").unwrap();
    call(
        &user,
        json!({"op":"upload","i":0,"datei":"test.bcf","label":"B","bytes":hex(&reply)}),
    )?;
    let response = a.register(id, &p)?.rows(&a)[1].0.clone();
    let data = a.get(&response, &p, false)?;
    assert_eq!(s.accept_bcf(&data)?, 1);
    assert_eq!(s.accept_bcf(&data)?, 0);
    call(
        &a,
        json!({"op":"recht","f":1,"ordner":"Koordination","pruefen":false}),
    )?;
    assert!(user.get(&r, &p, false).is_err());
    Ok(())
}
