//! Lokales BCF-XML-3.0-Profil. Keine Archivpfade auf die Platte entpacken.
use crate::koord::{hash, Hit, Issue};
use std::io::{Cursor, Read, Write};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};
type Resultat<T> = Result<T, Box<dyn std::error::Error>>;
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
pub fn frame(h: &Hit) -> (f64, f64, f64) {
    let span = h
        .shapes
        .iter()
        .flat_map(|b| {
            [0, 1].map(|i| {
                (b.lo[i] - h.point[i])
                    .abs()
                    .max((b.hi[i] - h.point[i]).abs())
            })
        })
        .fold(100., f64::max)
        * 2.3;
    (h.point[0], h.point[1], span)
}
pub fn pixel(h: &Hit, x: f64, y: f64) -> [u8; 3] {
    let mut mask = 0;
    for (i, b) in h.shapes.iter().enumerate() {
        if x >= b.lo[0] && x <= b.hi[0] && y >= b.lo[1] && y <= b.hi[1] {
            mask |= 1 << i
        }
    }
    match mask {
        1 => [34, 56, 80],
        2 => [0, 167, 182],
        3 if h.gap < 0. => [198, 47, 38],
        3 => [213, 139, 23],
        _ => [244, 247, 250],
    }
}
fn snapshot(h: &Hit) -> Resultat<Vec<u8>> {
    let (x, y, span) = frame(h);
    let img = image::RgbImage::from_fn(640, 640, |i, j| {
        image::Rgb(pixel(
            h,
            x + (i as f64 / 640. - 0.5) * span,
            y + (0.5 - j as f64 / 640.) * span,
        ))
    });
    let mut data = Cursor::new(vec![]);
    img.write_to(&mut data, image::ImageFormat::Png)?;
    Ok(data.into_inner())
}
pub fn export(q: &Issue, h: &Hit, source: &str) -> Resultat<Vec<u8>> {
    if q.title.trim().is_empty() || q.note.trim().is_empty() || !q.active() {
        return Err("Betreff und Rückfrage für offenen Vorgang erforderlich".into());
    }
    let g = &q.guid;
    let vid = crate::koord::uuid(&h.key);
    let cid = crate::koord::uuid(&format!("{g}{}", q.note));
    let date = chrono::Utc::now().to_rfc3339();
    let owner = if q.owner.trim().is_empty() {
        String::new()
    } else {
        format!("<AssignedTo>{}</AssignedTo>", esc(&q.owner))
    };
    let files = h
        .models
        .iter()
        .map(|m| format!("<File><Filename>{}</Filename></File>", esc(m)))
        .collect::<String>();
    let xml = format!(
        r#"<Markup><Header><Files>{files}</Files></Header><Topic Guid="{g}" TopicType="Issue" TopicStatus="Open"><Title>{}</Title><CreationDate>{date}</CreationDate><CreationAuthor>KIONOV.coordinate</CreationAuthor>{owner}<Description>{}</Description><Comments><Comment Guid="{cid}"><Date>{date}</Date><Author>KIONOV.coordinate</Author><Comment>{}</Comment><Viewpoint Guid="{vid}"/></Comment></Comments><Viewpoints><ViewPoint Guid="{vid}"><Viewpoint>viewpoint.bcfv</Viewpoint><Snapshot>snapshot.png</Snapshot></ViewPoint></Viewpoints></Topic></Markup>"#,
        esc(&q.title),
        esc(source),
        esc(&q.note)
    );
    let components=h.pair.iter().zip(&h.models).map(|(id,m)|if m!="PLAN"&&id.len()==22{format!(r#"<Component IfcGuid="{}"/>"#,esc(id))}else{format!("<Component><OriginatingSystem>{}</OriginatingSystem><AuthoringToolId>{}</AuthoringToolId></Component>",esc(m),esc(id))}).collect::<String>();
    let (x, y, span) = frame(h);
    let z = h.shapes[0].hi[2].max(h.shapes[1].hi[2]) + span;
    let view = format!(
        r#"<VisualizationInfo Guid="{vid}"><Components><Selection>{components}</Selection><Visibility DefaultVisibility="true"/></Components><OrthogonalCamera><CameraViewPoint><X>{}</X><Y>{}</Y><Z>{}</Z></CameraViewPoint><CameraDirection><X>0</X><Y>0</Y><Z>-1</Z></CameraDirection><CameraUpVector><X>0</X><Y>1</Y><Z>0</Z></CameraUpVector><ViewToWorldScale>{}</ViewToWorldScale><AspectRatio>1</AspectRatio></OrthogonalCamera></VisualizationInfo>"#,
        x / 1000.,
        y / 1000.,
        z / 1000.,
        span / 1000.
    );
    let mut zip = ZipWriter::new(Cursor::new(vec![]));
    for (name,data) in [("bcf.version".into(),br#"<Version VersionId="3.0"/>"#.as_slice()),("extensions.xml".into(),b"<Extensions><TopicTypes><TopicType>Issue</TopicType></TopicTypes><TopicStatuses><TopicStatus>Open</TopicStatus></TopicStatuses></Extensions>"),(format!("{g}/markup.bcf"),xml.as_bytes()),(format!("{g}/viewpoint.bcfv"),view.as_bytes()),(format!("{g}/snapshot.png"),snapshot(h)?.as_slice())]{
 zip.start_file(name,SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored))?;zip.write_all(data)?
 }
    Ok(zip.finish()?.into_inner())
}
pub fn feedback(data: &[u8], q: &mut Issue) -> Resultat<usize> {
    let mut zip = ZipArchive::new(Cursor::new(data))?;
    let mut read = |path: &str| -> Resultat<String> {
        let f = zip.by_name(path)?;
        let mut s = String::new();
        f.take(2_000_001).read_to_string(&mut s)?;
        if s.len() > 2_000_000 {
            return Err("BCF-XML zu groß".into());
        }
        Ok(s)
    };
    let ver = read("bcf.version")?;
    if roxmltree::Document::parse(&ver)?
        .root_element()
        .attribute("VersionId")
        != Some("3.0")
    {
        return Err("BCF 3.0 erforderlich".into());
    }
    let xml = read(&format!("{}/markup.bcf", q.guid))?;
    let doc = roxmltree::Document::parse(&xml)?;
    let topic = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("Topic"))
        .ok_or("Thema fehlt")?;
    if topic.attribute("Guid") != Some(q.guid.as_str()) {
        return Err("Andere Themenkennung".into());
    }
    let mut comments = q.comments.clone();
    for n in topic
        .children()
        .filter(|n| n.has_tag_name("Comments"))
        .flat_map(|n| n.children())
        .filter(|n| n.has_tag_name("Comment"))
    {
        let id = n.attribute("Guid").ok_or("Kommentarkennung fehlt")?;
        let field = |tag: &str| {
            n.children()
                .find(|x| x.has_tag_name(tag))
                .and_then(|x| x.text())
                .unwrap_or("")
        };
        let msg = field("Comment");
        if msg.trim().is_empty()
            || id == crate::koord::uuid(&format!("{}{}", q.guid, q.note)) && msg == q.note
        {
            continue;
        }
        let line = format!("{} · {} · {msg}", field("Author"), field("Date"));
        if comments
            .insert(id.to_string(), line.clone())
            .is_some_and(|s| s != line)
        {
            return Err("Abweichende Rückmeldung mit gleicher Kennung".into());
        }
    }
    let count = comments.len() - q.comments.len();
    if count > 0 {
        q.comments = comments;
        q.log
            .push(format!("BCF · {count} Kommentare · {}", hash(data)))
    }
    Ok(count)
}
