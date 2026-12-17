# Fachmodelle prüfen

Öffne **Fachmodelle** im Bereich Koordination oder über Strg+K. **Konflikte** enthält weiterhin den einzelnen Übungsschnitt. Die Prüfliste, der BCF-Austausch und die Nachprüfung liegen unter **Fachmodelle**.

## Abnahme mit Testdaten

1. Im Beispiel **+1 Geschoss** wählen. Die Lüftung liegt 3.200 mm zu hoch. Der Lauf ist gesperrt. Astra zeigt die aus beiden Punkten errechnete Korrektur. **Vorschlag anwenden** trägt sie ein. Alternativ je Modell **Einpassen** wählen. Die Lage kann man manuell ändern und mit Strg+Z zurücknehmen.
2. Beide Kontrollpunktpaare vergleichen. Jede Lage einzeln bestätigen. Ein Fehler über 1 mm an einem der beiden Punkte sperrt die Prüfung. Eine Änderung der Transformation hebt die Bestätigung auf.
3. Mit 50 mm Mindestabstand und leeren Klassenfeldern prüfen. Es entstehen zwölf Treffer in sieben Vorgängen. K-017 umfasst drei Teilkörperpaare mit je 80 mm Überdeckung. Jeder Treffer hat eine eigene Kennung und Draufsicht. Rot markiert die Projektion einer Überschneidung, Orange einen unterschrittenen Abstand. Über die Prüfmatrix lassen sich Modellpaare filtern.
4. Eine Rückfrage mit Astra vorbereiten, Betreff, Zuständigkeit und Text bearbeiten. **Treffer abtrennen** übernimmt die bisherigen Kommentare für beide Vorgänge. Strg+Z nimmt die Änderung zurück. Eine Ausnahme lässt sich mit Grund, Themenbezug und Enddatum dokumentieren. Sie unterdrückt keinen Befund.
5. Als Ziel einen neuen Dateinamen mit Endung .bcf oder .bcfzip wählen. **BCF 3.0 speichern** schreibt den ausgewählten Vorgang mit aktueller Rückfrage, Modellbezug, Kamera, Auswahl und PNG. Das Bild zeigt die beiden Prüfkörper von oben. Externe Kommentare über **Rückmeldung einlesen** aus dem Ordner derselben Themen-GUID importieren. Gleiche Kommentar-GUIDs werden einmal übernommen. Abweichender Inhalt unter derselben GUID führt zum Abbruch. Es gibt keine automatische Statusübernahme, Synchronisation oder Zustellung.
6. **Kanal abgesenkt** wählen und beide Lagen bestätigen. Die Nachprüfung mit denselben Regeln bietet bei 50 mm Fuge den Abschluss zur Bestätigung an. **Kanal fehlt** ergibt „Nicht prüfbar“. **Ausgangslage** findet die bestehende Themenkennung wieder. Eine geänderte Regel erlaubt keinen direkten Abschlussvergleich.
7. Strg+S speichert den gesamten Arbeitsstand als neue lokale JSON-Datei. Der Entwurf enthält Geometrie, Quellen, Kommentare und Prüfverlauf. Vertraulich behandeln. Das Limit beträgt 16 MiB. Rücknahme betrifft die lokale Sitzung. Bereits exportierte Dateien bleiben bestehen.

## Eigene Lieferung

Öffne die .kplan-Datei und wähle unter **Fachmodelle** eine UTF-8-JSON-Datei neben den beiden IFC4-STEP-Dateien. Die folgende Struktur ist eine lokale Ergänzung für den Prüflauf. Die Platzhalter durch Werte aus den tatsächlichen Quellen ersetzen. Beide Modellnamen über alle Lieferungen stabil halten.

```json
{
  "project": "<PLAN-Projektkennung>",
  "plan_digest": "<interner Prüfwert aus Fachmodelle>",
  "target_m": [[0,0,0],[6,0,0]],
  "wall_base_m": {"<PLAN-Wandkennung>": 0.0},
  "links": [
    {"name":"Tragwerk","revision":"T1","file":"T.ifc","hash":"sha256:<64 kleine Hexzeichen>","refs":["#41","#42"]},
    {"name":"Lüftung","revision":"L1","file":"L.ifc","hash":"sha256:<64 kleine Hexzeichen>","refs":["#51","#52"]}
  ]
}
```

- Die Zahlen im Beispiel sind synthetisch. Die beiden PLAN-Kontrollpunkte in Metern aus dem freigegebenen Bezugssystem übernehmen. Ihre XY-Lagen müssen verschieden sein. In derselben Reihenfolge zwei IFCLOCALPLACEMENT-Referenzen oder zwei bereits im Projektbezug liegende IFCCARTESIANPOINT-Referenzen angeben. Ein isolierter lokaler Profilpunkt ist ungeeignet. Die Auswahl der richtigen Marken und die Zuordnung zur Lieferung verantwortet die koordinierende Person.
- Den IFC-Dateihash ermittelt in PowerShell beispielsweise `"sha256:" + (Get-FileHash -Algorithm SHA256 -LiteralPath .\T.ifc).Hash.ToLowerInvariant()`. Pro Datei höchstens 64 MB. Das IFC-Projekt liefert m oder mm. Die Placement-Kette einschließlich lokaler Profil- und Körperachsen bestimmt die Lage. Wie in VIEW wird der Weltursprung separat in Metern ausgewiesen. Die Draufsicht verändert keine Geometrie.
- `wall_base_m` benennt den PLAN-Prüfumfang. Jede einbezogene durchgehende Wand benötigt eine bekannte absolute Unterkante in Metern. Achse, Dicke und Höhe stammen aus PLAN. Bei leerem Objekt {} werden nur die zwei Fachmodelle gegeneinander geprüft. Wände mit Öffnungen und nicht orthogonale Wände bleiben ausgenommen.
- Die Transformation dreht um die Z-Achse in Vierteldrehungen und verschiebt anschließend in mm. Beide Referenzpunkte müssen übereinstimmen. Änderungen oder neue Lieferungen erfordern eine erneute Bestätigung. Beim Laden eines Entwurfs bleiben die gespeicherten Befunde sichtbar. Vor der nächsten Prüfung oder Ausgabe die aktuelle Lieferung erneut auswählen und laden. Vor Lauf und Ausgabe werden die Quellen erneut gelesen.
- Bei gleicher PLAN-Revision den bisherigen Entwurf öffnen und die nächste Lieferung laden. Bei neuer PLAN-Revision zuerst die neue .kplan öffnen. In einem leeren Koordinationsstand über **Vorgänge aus vorherigem PLAN-Entwurf übernehmen** den bisherigen Entwurf desselben Projekts auswählen. Nur Vorgänge, Operationshistorie und Regeln werden übernommen. Dann die neue Lieferung mit aktualisiertem Prüfwert laden. Ein fremder Stand lässt sich weiterhin nicht als aktueller Entwurf öffnen.

## Prüfumfang und Grenzen

Der lokale Prüfkern unterstützt IFCBLOCK und gerade IFCEXTRUDEDAREASOLID mit IFCRECTANGLEPROFILEDEF und achsparallelen Endlagen. Er misst die gemeinsame Länge auf der kleinsten Überdeckungsachse oder den euklidischen Abstand der Körper. Die Quader sind für diese Geometrien die tatsächlichen Vollkörper. Reine Berührung gilt bei Mindestabstand null als frei. Es gibt keine Ersatzprüfung über Hüllboxen unbekannter Formen. Boolesche Operationen, gemappte Geometrie, Aussparungen, beliebige Drehwinkel und weitere IFC-Formen benötigen einen erweiterten Geometriekern. Die angezeigten Auslassungen beziehen sich auf erkannte Produktdarstellungen. Eine leere Trefferliste belegt keine vollständige Modellfreiheit.

Die Prüfung läuft lokal für kleine Teillieferungen mit höchstens fünf Millionen Körperpaaren und 2.000 Treffern. Leere Klassenfelder lassen alle erkannten Klassen zu. Zwei Namen wie IFCBEAM und IFCDUCTSEGMENT begrenzen die Prüfung unabhängig von der Reihenfolge. Bauteilpaar, Modellnamen und Nähe zum ersten Treffer einer Gruppe (800 mm) bestimmen die Zuordnung. Das ist eine lokale Regel. Verschobene oder mehrdeutige Kreuzungen und manuell getrennte Gruppen müssen kontrolliert werden. Bei fehlender Disziplin ist keine neue vollständige Lieferung möglich. Ein verschwundenes Objekt erlaubt keinen Abschluss.

## Rückgabe an PLAN

Optional enthält die Lieferung unter `request` den unveränderten Auftrag nach [gemeinsamem Vertrag](Koordination.md). Für den lokalen Entwurf werden zusätzlich zu Projekt und Revision die Felder `book.meta.modelId` und `book.meta.snapshotHash` im PLAN-Stand benötigt. Diese Anbindung ist mit PLAN abzustimmen. Fehlen sie, bleibt die Rückgabe gesperrt. Weder der interne Revisionsprüfwert noch der IFC-Dateihash ersetzen den Snapshot. Der Fokus muss sich eindeutig auf das gewählte Bauteilpaar beziehen.

Im Beispiel stammt der Auftrag aus [uebergabe.json](../beispiele/uebergabe.json). Ein neues .json-Ziel und **PLAN-Entwurf speichern** erzeugen request und result mit coordination.topicDraft, baseRevision, undoRef und payload. Die Beispieldaten tragen fixtureOnly im payload. Eine geänderte Rückgabe unter derselben operationId wird innerhalb des gespeicherten Standes abgewiesen. Die Datei enthält keine Freigabe. Autorisierung und produktive Übernahme in PLAN sowie der CDE-Transport stehen aus. Astra arbeitet lokal nach Regeln ohne externen KI-Dienst.
