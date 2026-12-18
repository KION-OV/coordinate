use super::*;
#[test]
fn lieferung_und_nachpruefung() {
    let p = Plan::beispiel();
    let mut s = Stand::default();
    s.demo(&p, 3).unwrap();
    for m in &mut s.models {
        m.confirmed = true
    }
    assert!(s.run_checks(&p).is_err());
    s.models[2].suggest(s.target);
    assert_eq!(s.models[2].shift[2], -3200.);
    assert!(s.run_checks(&p).is_err());
    s.models[2].confirmed = true;
    s.run_checks(&p).unwrap();
    assert_eq!(s.issues.len(), 7);
    let ids: HashSet<_> = s
        .issues
        .iter()
        .flat_map(|q| q.hits.iter().map(|h| &h.key))
        .collect();
    assert_eq!(ids.len(), 12);
    let q = &s.issues[0];
    assert_eq!(q.hits.len(), 3);
    assert_eq!(q.hits[0].gap, -80.);
    let guid = q.guid.clone();
    s.propose();
    let v = s.exchange(&p).unwrap();
    assert_eq!(v["result"]["undoRef"], "coordinate-test-01");
    s.request.as_mut().unwrap()["revisionId"] = json!("P28");
    assert!(s.exchange(&p).is_err());
    s.split(1);
    assert_eq!(s.issues.len(), 8);
    s.run_checks(&p).unwrap();
    assert_eq!(s.issues.len(), 8);
    for mode in [0, 1, 2, 0] {
        s.demo(&p, mode).unwrap();
        for m in &mut s.models {
            m.confirmed = true
        }
        s.run_checks(&p).unwrap();
        assert_eq!(s.issues[0].guid, guid);
        let q = &s.issues[0];
        match mode {
            1 => assert!(q.status.starts_with("Abschluss prüfen · 50")),
            2 => assert_eq!(q.status, "Nicht prüfbar"),
            _ => assert!(q.active()),
        }
    }
}
#[test]
fn bcf_antwort() {
    let p = Plan::beispiel();
    let mut s = Stand::default();
    s.demo(&p, 0).unwrap();
    for m in &mut s.models {
        m.confirmed = true
    }
    s.run_checks(&p).unwrap();
    s.propose();
    let q = &mut s.issues[0];
    let b = bcf::export(q, &q.hits[0], "A & B").unwrap();
    if let Some(path) = std::env::var_os("COORDINATE_PROBE") {
        fresh(Path::new(&path), &b).unwrap();
        let reply = Path::new(&path).with_extension("reply.bcf");
        if reply.is_file() {
            let bytes = fs::read(reply).unwrap();
            let mut external = q.clone();
            assert_eq!(bcf::feedback(&bytes, &mut external).unwrap(), 1);
            assert_eq!(bcf::feedback(&bytes, &mut external).unwrap(), 0);
        }
    }
    assert_eq!(bcf::feedback(&b, q).unwrap(), 0);
    let mut answer = q.clone();
    answer.note = "Rückfrage & Antwort".into();
    let b = bcf::export(&answer, &answer.hits[0], "Test").unwrap();
    assert_eq!(bcf::feedback(&b, q).unwrap(), 1);
    assert_eq!(bcf::feedback(&b, q).unwrap(), 0);
}
#[test]
fn ifc_platzierung() {
    let s = IFC;
    let (_, refs, b, ..) = ifc::read(s, &["#9".into(), "#10".into()]).unwrap();
    assert_eq!(refs[1], [2000., 0., 6400.]);
    assert_eq!(b[0].lo, [1900., -250., 6400.]);
    let mut c = b[0].clone();
    c.lo[2] = b[0].hi[2];
    c.hi[2] += 100.;
    assert_eq!(measure(&c, &b[0]).1, 0.);
    let furniture = IFC.replace("IFCBEAM('1234567890123456789012'", "IFCFURNITURE($");
    let (_, _, parts, notes, ..) = ifc::read(&furniture, &["#9".into(), "#10".into()]).unwrap();
    assert!(parts[0].id.starts_with("local:") && parts[0].id.ends_with("/#11"));
    assert!(notes.iter().any(|s| s.contains("GlobalId")));
    let round = IFC.replace(
        "IFCRECTANGLEPROFILEDEF(.AREA.,$,$,0.2,0.5)",
        "IFCCIRCLEPROFILEDEF(.AREA.,$,$,0.1)",
    );
    let (_, _, curved, missing, ..) = ifc::read(&round, &["#9".into(), "#10".into()]).unwrap();
    assert_eq!(curved.len(), 1, "{missing:?}");
    assert!(curved[0].mesh.len() > 12);
    assert!((curved[0].lo[2] - 6400.).abs() < 0.1);
}
pub(super) const IFC:&str="ISO-10303-21;HEADER;FILE_SCHEMA(('IFC4'));ENDSEC;DATA;
 #1=IFCPROJECT('A',$,$,$,$,$,$,(#6),#2);
 #2=IFCUNITASSIGNMENT((#3));#3=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);
 #4=IFCCARTESIANPOINT((0.,0.,0.));#5=IFCAXIS2PLACEMENT3D(#4,$,$);
 #6=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-5,#5,$);
 #7=IFCCARTESIANPOINT((1.,0.,3.2));#8=IFCAXIS2PLACEMENT3D(#7,$,$);
 #9=IFCLOCALPLACEMENT($,#8);#10=IFCLOCALPLACEMENT(#9,#8);
 #11=IFCBEAM('1234567890123456789012',$,$,$,$,#10,#12,$,$);
 #12=IFCPRODUCTDEFINITIONSHAPE($,$,(#13));
 #13=IFCSHAPEREPRESENTATION(#6,'Body','SweptSolid',(#14));
 #14=IFCEXTRUDEDAREASOLID(#15,#5,#16,1.);
 #15=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,0.2,0.5);#16=IFCDIRECTION((0.,0.,1.));ENDSEC;END-ISO-10303-21;";

#[test]
fn schräge_körper_und_abstand() {
    let b = Body {
        part: String::new(),
        open: false,
        id: "test".into(),
        kind: "test".into(),
        lo: [-500., -50., 0.],
        hi: [500., 50., 100.],
        mesh: Default::default(),
    };
    let at = |y: f64| {
        crate::geometrie::body(
            "rot".into(),
            "B".into(),
            crate::geometrie::faces(&b)
                .into_iter()
                .map(|t| {
                    t.map(|[a, b, z]| {
                        [
                            (a - b - y) * 0.5_f64.sqrt(),
                            (a + b + y) * 0.5_f64.sqrt(),
                            z,
                        ]
                    })
                })
                .collect(),
        )
    };
    let a = at(0.);
    assert!(crate::geometrie::closed(&a.mesh));
    assert!(bounds(&a, &at(130.)).1 < 0.);
    assert!((measure(&a, &at(130.)).1 - 30.).abs() < 1e-6);
    assert!(measure(&a, &at(100.)).1.abs() < 1e-6);
    assert!(measure(&a, &at(90.)).1 < 0.);
}
#[test]
fn offene_und_getrennte_teile() {
    use crate::geometrie::{components, faces};
    let a = Body {
        part: String::new(),
        open: false,
        mesh: Default::default(),
        id: "Teil".into(),
        kind: "IFCBEAM".into(),
        lo: [0.; 3],
        hi: [100.; 3],
    };
    let mut b = a.clone();
    b.lo[0] = 3000.;
    b.hi[0] = 3100.;
    let mut f = faces(&a);
    f.extend(faces(&b));
    f.push([[0., 0., 130.], [40., 0., 130.], [0., 40., 130.]]);
    let (parts, dropped) = components("Teil", "IFCBEAM", f);
    assert_eq!((parts.len(), dropped), (3, 0));
    let sheet = parts.iter().find(|p| p.open).unwrap();
    assert!(valid(sheet));
    assert!((measure(sheet, &a).1 - 30.).abs() < 1e-6);
    let bodies: Vec<_> = (0..10000)
        .map(|i| {
            let mut b = a.clone();
            b.lo[0] += i as f64 * 500.;
            b.hi[0] += i as f64 * 500.;
            b
        })
        .collect();
    let index = index::Index::new(&bodies, &HashSet::new(), &["A".into(), "B".into()]);
    let list = index.candidates(&bodies[5000], 50.);
    assert!(list.contains(&5000) && list.len() < 30);
}

#[test]
fn nachpruefung_plan_z() -> R<()> {
    let mut p = Plan::beispiel();
    let mut s = Stand::default();
    s.demo(&p, 0)?;
    for m in &mut s.models {
        m.confirmed = true
    }
    let mut wall = s.models[1].bodies[0].clone();
    wall.kind = "WAND".into();
    wall.id = "wand-test".into();
    s.models[0].bodies.push(wall);
    s.run_checks(&p)?;
    let id = s
        .issues
        .iter()
        .find(|q| q.hits[0].pair[0] == "wand-test")
        .unwrap()
        .guid
        .clone();
    p.bezug.revision = "Revision B".into();
    p.bezug.digest = hash(b"Revision B");
    let model = &mut s.models[0];
    model.hash = p.bezug.digest.clone();
    model.revision = p.bezug.revision.clone();
    model.bodies[0].lo[2] += 20.;
    model.bodies[0].hi[2] += 20.;
    s.run_checks(&p)?;
    let issue = s.issues.iter().find(|q| q.guid == id).unwrap();
    assert_eq!(issue.plan_z, Some([2720., 3270.]));
    assert!(issue
        .log
        .iter()
        .any(|line| line.contains("PLAN Z von 2700.00") && line.contains("2720.00")));
    Ok(())
}
