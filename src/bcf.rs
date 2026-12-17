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
fn frame(h: &Hit, zoom: f64, elevation: bool) -> (f64, f64, f64) {
    let second = if elevation { 2 } else { 1 };
    let span = h
        .shapes
        .iter()
        .flat_map(|b| {
            [0, second].map(|i| {
                (b.lo[i] - h.point[i])
                    .abs()
                    .max((b.hi[i] - h.point[i]).abs())
            })
        })
        .fold(100., f64::max)
        * 2.3;
    (
        h.point[0],
        h.point[second],
        span / if zoom > 0. { zoom } else { 1. },
    )
}
pub fn raster(h: &Hit, zoom: f64, elevation: bool) -> image::RgbImage {
    let (x, y, span) = frame(h, zoom, elevation);
    let point = |p: crate::koord::V| {
        glam::DVec2::new(
            320. + 640. * (p[0] - x) / span,
            320. - 640. * (p[if elevation { 2 } else { 1 }] - y) / span,
        )
    };
    let mut mask = vec![0u8; 640 * 640];
    for (index, b) in h.shapes.iter().enumerate() {
        for t in crate::geometrie::faces(b) {
            let [a, b, c] = t.map(point);
            let area = (b - a).perp_dot(c - a);
            if area.abs() < 1e-10 {
                continue;
            }
            let lo = a.min(b).min(c).max(glam::DVec2::ZERO).floor();
            let hi = a.max(b).max(c).min(glam::DVec2::splat(640.)).ceil();
            for j in lo.y as usize..hi.y as usize {
                for i in lo.x as usize..hi.x as usize {
                    let q = glam::DVec2::new(i as f64 + 0.5, j as f64 + 0.5) - a;
                    let u = q.perp_dot(c - a) / area;
                    let v = (b - a).perp_dot(q) / area;
                    if u >= 0. && v >= 0. && u + v <= 1. {
                        mask[j * 640 + i] |= 1 << index
                    }
                }
            }
        }
    }
    image::RgbImage::from_fn(640, 640, |i, j| {
        image::Rgb(match mask[(j * 640 + i) as usize] {
            1 => [34, 56, 80],
            2 => [0, 167, 182],
            3 if h.role() == "Schwenkbereich" => [213, 139, 23],
            3 if h.gap < 0. => [198, 47, 38],
            3 => [213, 139, 23],
            _ => [244, 247, 250],
        })
    })
}
fn snapshot(q: &Issue, h: &Hit) -> Resultat<Vec<u8>> {
    let img = raster(h, q.zoom, q.elevation);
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
    let mut history = String::new();
    for (id, line) in &q.comments {
        let mut parts = line.splitn(3, " · ");
        if let (Some(author), Some(stamp), Some(msg)) = (parts.next(), parts.next(), parts.next()) {
            if id != &cid {
                history.push_str(&format!(r#"<Comment Guid="{}"><Date>{}</Date><Author>{}</Author><Comment>{}</Comment></Comment>"#,esc(id),esc(stamp),esc(author),esc(msg)))
            }
        }
    }
    let xml = format!(
        r#"<Markup><Header><Files>{files}</Files></Header><Topic Guid="{g}" TopicType="Issue" TopicStatus="Open"><Title>{}</Title><CreationDate>{date}</CreationDate><CreationAuthor>KIONOV.coordinate</CreationAuthor>{owner}<Description>{}</Description><Comments><Comment Guid="{cid}"><Date>{date}</Date><Author>KIONOV.coordinate</Author><Comment>{}</Comment><Viewpoint Guid="{vid}"/></Comment>{history}</Comments><Viewpoints><ViewPoint Guid="{vid}"><Viewpoint>viewpoint.bcfv</Viewpoint><Snapshot>snapshot.png</Snapshot></ViewPoint></Viewpoints></Topic></Markup>"#,
        esc(&q.title),
        esc(&format!(
            "{source} · {} · {}",
            h.pair.join(" × "),
            h.measurement()
        )),
        esc(&q.note)
    );
    let components=h.pair.iter().zip(&h.models).map(|(id,m)|if m!="PLAN"&&id.len()==22{format!(r#"<Component IfcGuid="{}"/>"#,esc(id))}else{format!("<Component><OriginatingSystem>{}</OriginatingSystem><AuthoringToolId>{}</AuthoringToolId></Component>",esc(m),esc(id))}).collect::<String>();
    let (x, second, span) = frame(h, q.zoom, q.elevation);
    let (y, z, dy, dz, uy, uz) = if q.elevation {
        (
            h.shapes[0].lo[1].min(h.shapes[1].lo[1]) - span,
            second,
            1,
            0,
            0,
            1,
        )
    } else {
        (
            second,
            h.shapes[0].hi[2].max(h.shapes[1].hi[2]) + span,
            0,
            -1,
            1,
            0,
        )
    };
    let view = format!(
        r#"<VisualizationInfo Guid="{vid}"><Components><Selection>{components}</Selection><Visibility DefaultVisibility="true"/></Components><OrthogonalCamera><CameraViewPoint><X>{}</X><Y>{}</Y><Z>{}</Z></CameraViewPoint><CameraDirection><X>0</X><Y>{dy}</Y><Z>{dz}</Z></CameraDirection><CameraUpVector><X>0</X><Y>{uy}</Y><Z>{uz}</Z></CameraUpVector><ViewToWorldScale>{}</ViewToWorldScale><AspectRatio>1</AspectRatio></OrthogonalCamera></VisualizationInfo>"#,
        x / 1000.,
        y / 1000.,
        z / 1000.,
        span / 1000.
    );
    let mut zip = ZipWriter::new(Cursor::new(vec![]));
    for (name,data) in [("bcf.version".into(),br#"<Version VersionId="3.0"/>"#.as_slice()),("extensions.xml".into(),b"<Extensions><TopicTypes><TopicType>Issue</TopicType></TopicTypes><TopicStatuses><TopicStatus>Open</TopicStatus></TopicStatuses></Extensions>"),(format!("{g}/markup.bcf"),xml.as_bytes()),(format!("{g}/viewpoint.bcfv"),view.as_bytes()),(format!("{g}/snapshot.png"),snapshot(q,h)?.as_slice())]{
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

pub fn topics(data: &[u8]) -> Resultat<Vec<String>> {
    let zip = ZipArchive::new(Cursor::new(data))?;
    let names: Vec<_> = zip
        .file_names()
        .filter_map(|path| path.strip_suffix("/markup.bcf"))
        .map(str::to_owned)
        .collect();
    if names.is_empty() || names.len() > 1000 {
        return Err("Keine oder zu viele BCF-Themen.".into());
    }
    Ok(names)
}
