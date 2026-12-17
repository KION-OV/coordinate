# Fachmodelle prüfen

Öffne **Fachmodelle** im Bereich Koordination oder über Strg+K. **Konflikte** enthält weiterhin den einzelnen Übungsschnitt. Die Prüfliste, der BCF-Austausch und die Nachprüfung liegen unter **Fachmodelle**.

## Abnahme mit Testdaten

1. Im Beispiel **+1 Geschoss** wählen. Die Lüftung liegt 3.200 mm zu hoch. Der Lauf ist gesperrt. Astra zeigt die aus beiden Punkten errechnete Korrektur. **Vorschlag anwenden** trägt sie ein. Alternativ je Modell **Einpassen** wählen. Die Lage kann man manuell ändern und mit Strg+Z zurücknehmen.
2. Beide Kontrollpunktpaare vergleichen. Jede Lage einzeln bestätigen. Ein Fehler über 1 mm an einem der beiden Punkte sperrt die Prüfung. Eine Änderung der Transformation hebt die Bestätigung auf.
3. Mit 50 mm Mindestabstand und leeren Klassenfeldern prüfen. Es entstehen zwölf Treffer in sieben Vorgängen. K-017 umfasst drei Teilkörperpaare mit je 80 mm Überdeckung. Jeder Treffer hat eine eigene Kennung und Draufsicht. Rot markiert die Projektion einer Überschneidung, Orange einen unterschrittenen Abstand. Über die Prüfmatrix lassen sich Modellpaare filtern.
4. Eine Rückfrage mit Astra vorbereiten, Betreff, Zuständigkeit und Text bearbeiten. **Treffer abtrennen** übernimmt die bisherigen Kommentare für beide Vorgänge. Strg+Z nimmt die Änderung zurück. Eine Ausnahme lässt sich mit Grund, Themenbezug und Enddatum dokumentieren. Sie unterdrückt keinen Befund.
5. Als Ziel einen neuen Dateinamen mit Endung .bcf oder .bcfzip wählen. **BCF 3.0 speichern** schreibt den ausgewählten Vorgang mit aktueller Rückfrage, Modellbezug, Kamera, Auswahl und PNG. Das Bild verwendet die gewählte Draufsicht oder XZ-Ansicht und den eingestellten Zoom. Die Farben unterscheiden die Projektionen. Ein rot markierter Projektionsbereich kennzeichnet ein kollidierendes Paar, die Kontur zeigt keine exakte Schnittfläche. Externe Kommentare über **Rückmeldung einlesen** aus dem Ordner derselben Themen-GUID importieren. Gleiche Kommentar-GUIDs werden einmal übernommen. Abweichender Inhalt unter derselben GUID führt zum Abbruch. Es gibt keine automatische Statusübernahme, Synchronisation oder Zustellung.
6. **Kanal abgesenkt** wählen und beide Lagen bestätigen. Die Nachprüfung mit denselben Regeln bietet bei 50 mm Fuge den Abschluss zur Bestätigung an. **Kanal fehlt** ergibt „Nicht prüfbar“. **Ausgangslage** findet die bestehende Themenkennung wieder. Eine geänderte Regel erlaubt keinen direkten Abschlussvergleich.
7. Strg+S speichert den gesamten Arbeitsstand als neue lokale JSON-Datei. Der Entwurf enthält Geometrie, Quellen, Kommentare und Prüfverlauf. Vertraulich behandeln. Das Limit beträgt 256 MiB. Rücknahme betrifft die lokale Sitzung. Bereits exportierte Dateien bleiben bestehen.

## Eigene Projekte

1. In PLAN das Projekt anlegen oder öffnen und speichern. In coordinate mit Strg+O die .kplan öffnen. Der Koordinationsentwurf entsteht lokal. Die Datei in PLAN bleibt unverändert.
2. Unter **Fachmodelle → IFC-Dateien und PLAN-Geometrie** die beiden PLAN-Kontrollpunkte in Metern eingeben, jeweils drei Zahlen mit Leerzeichen. Zwei echte IFC-Dateien auswählen. Für jedes Modell eine stabile Kennung, die Revision und die zugehörigen Kontrollpunkte angeben. Zulässig sind STEP-Referenzen wie #41 oder frei eingegebene Projektkoordinaten in Metern. Bei manuellen Angaben liegt die Zuordnung der Marken zur Geometrie bei der koordinierenden Person.
3. Unter **Geschosse, Öffnungen und Bauteile ergänzen** die Unterkante der Wände je Geschoss in Metern eintragen. Das Programm übernimmt die Wandachsen, Dicken und Höhen aus PLAN. Für eine Öffnung die erste und letzte Position entlang der Wandachse sowie Unter- und Oberkante relativ zur Wandbasis angeben. Alle vier Angaben in Metern, durch Leerzeichen getrennt. Das Programm zerlegt die Wand an den Aussparungen. Wände mit ungeklärten Aussparungen bleiben offen. Für ein beliebiges PLAN-Bauteil kann ein expliziter Vollkörper mit sechs Zahlen angegeben werden, zuerst das Minimum und dann das Maximum in XYZ. Diese lokale Ersatzgeometrie geht vor. Die Eingabe löschen, um wieder die PLAN-Geometrie zu verwenden.
4. **Lieferung einlesen und abgleichen**. Namen und Dateiprüfwerte kontrollieren. Die Anwendung zeigt den Umfang und die ausgelassenen Darstellungen je Modell. Der direkte Import unterstützt je Datei bis 256 MB. Die Z-Drehung ist in Grad frei wählbar. Aus den beiden Kontrollpunkten kann Astra Drehung und Verschiebung berechnen. Die Bestätigung erfolgt pro Modell. Angezeigte Geometrie oder Zoom beeinflussen den Prüfstand nicht.
5. Regel wählen. Über **Prüfsätze speichern und auswählen** lassen sich mehrere Klassenpaare und Mindestabstände im Arbeitsstand sichern. Pro Lauf wird eine Regel geprüft. Abbruch verwirft das ausstehende Ergebnis. Bei einem neuen Stand die IFC-Dateien erneut auswählen und die Revisionsangaben aktualisieren. Ungeklärte Geometrie und geänderte Regeln erlauben keinen automatischen Abschluss.
6. Das **Prüfprotokoll für alle Vorgänge** als neue JSON-Datei speichern. Es enthält Modellstände, Regel, Auslassungen, Zuordnung, Messungen, Belege und Verlauf. Für die weitere Arbeit mit Strg+S einen separaten Fachentwurf speichern. Beim Wiederöffnen zuerst dieselbe .kplan auswählen. Die IFC-Pfade werden aus Datenschutzgründen nicht automatisch aus einem Entwurf geöffnet. Vor einer erneuten Prüfung oder Ausgabe die Dateien wieder auswählen und abgleichen.
7. Bei einem Wechsel des PLAN-Stands die neue .kplan öffnen und vor dem Einlesen der Fachmodelle die Vorgänge aus dem bisherigen Entwurf desselben Projekts übernehmen. Die bisherigen Maße und Bauteilkennungen überprüfen. Die neue Messung entscheidet über den Befund.

## Alternative mit Lieferbeschreibung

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
- Die Transformation dreht um die Z-Achse und verschiebt anschließend in mm. Beide Referenzpunkte müssen übereinstimmen. Änderungen oder neue Lieferungen erfordern eine erneute Bestätigung. Beim Laden eines Entwurfs bleiben die gespeicherten Befunde sichtbar. Vor der nächsten Prüfung oder Ausgabe die aktuelle Lieferung erneut auswählen und laden. Vor Lauf und Ausgabe werden die Quellen erneut gelesen.
- Bei gleicher PLAN-Revision den bisherigen Entwurf öffnen und die nächste Lieferung laden. Bei neuer PLAN-Revision zuerst die neue .kplan öffnen. In einem leeren Koordinationsstand über **Vorgänge aus vorherigem PLAN-Entwurf übernehmen** den bisherigen Entwurf desselben Projekts auswählen. Vorgänge, Operationshistorie, Regeln und Eingaben der bisherigen Lieferung werden übernommen. Die alte Prüfung und Lagebestätigung gelten nicht weiter. Dann die neue Lieferung mit aktualisiertem Prüfwert laden. Ein fremder Stand lässt sich weiterhin nicht als aktueller Entwurf öffnen.

## Prüfumfang und Grenzen

Der STEP-Leser wertet IFC4 und IFC2X3 mit SI-Längeneinheiten m und mm aus. Bei achsparallelen IFCBLOCK und geraden IFCEXTRUDEDAREASOLID mit Rechteckprofil misst der Kern analytisch. Bei anderen Formen löst IFC-Lite die Geometrie als Dreiecksnetz auf. Die Anwendung rechnet die ausgegebenen Scheitelpunkte in IFC-Projektkoordinaten mit Z nach oben zurück. Das Prüfergebnis bezieht sich bei gekrümmten Formen auf die tessellierte Geometrie. Offene Netze, nicht unterstützte Darstellungen und unvollständige Modelle können keine vollständige Kollisionsfreiheit belegen.

Ein räumlicher Index begrenzt die Kandidaten. Der Geometriekern prüft Dreiecke, Kantenabstände und das Innere geschlossener Körper. Für Netzkonflikte wird eine Durchdringung ohne numerische Eindringtiefe ausgewiesen. Für getrennte Körper wird der Abstand gemessen. Bei Quadern nennt die Überdeckung die kleinste gemeinsame Achslänge. Berührung allein zählt bei 0 mm als frei. Rechenzeit und Speicher hängen von der Komplexität ab. Für mehr als 50.000 Treffer den Prüfsatz eingrenzen.

Leere Klassenfelder lassen alle erkannten Klassen zu. Zwei Namen wie IFCBEAM und IFCDUCTSEGMENT begrenzen die Prüfung unabhängig von der Reihenfolge. Bauteilpaar, Modellnamen und Nähe zum ersten Treffer einer Gruppe (800 mm) bestimmen die Zuordnung. Das ist eine lokale Regel. Verschobene oder mehrdeutige Kreuzungen und manuell getrennte Gruppen müssen kontrolliert werden. Bei fehlender Disziplin ist keine neue vollständige Lieferung möglich. Ein verschwundenes Objekt erlaubt keinen Abschluss.

## Rückgabe an PLAN

Einen Auftrag in PLAN unter **Baustelle → Fachmodule** erteilen. In coordinate mit **PLAN-Auftrag verknüpfen** bewusst auswählen. Der gemeinsame [Registeradapter](../src/planauftrag.rs) liest den Auftrag im aktuellen Benutzerkonto. Der Auftrag bleibt an Projekt, Modell, angezeigte Revision, Revisionsprüfwert und Operation gebunden. Die Fokusobjekte müssen eindeutig zum gewählten Paar gehören. Der JSON-Import einer Lieferung allein erteilt keine Berechtigung.

Nach Prüfung Betreff und Rückfrage ergänzen. Ein neues .json-Ziel und **PLAN-Entwurf prüfen und speichern** erzeugen request und result mit coordination.topicDraft, baseRevision, undoRef und payload. Die Anwendung liest die Quelle erneut und gleicht den Auftrag unmittelbar vor der Ausgabe ab. Ein zurückgezogener Auftrag sperrt die Rückgabe. Die lokale Arbeit und BCF bleiben unabhängig davon möglich. Geänderte Inhalte unter einer bereits im Entwurf gespeicherten operationId werden abgewiesen. Die Datei wird in PLAN separat geprüft und übernommen. Keine automatische Freigabe oder Veröffentlichung.

Im Beispiel stammt der Auftrag aus [uebergabe.json](../beispiele/uebergabe.json). Die Beispieldaten tragen fixtureOnly im payload.

## Astra mit einem lokalen Sprachmodell

Ohne Modell stehen die gekennzeichneten Regelvorschläge bereit. Für KI unter **Fachmodelle → Astra → KI auf diesem Rechner** den Port und Namen eines bereits lokal bereitgestellten Modells mit OpenAI-kompatibler Chat-Completions-Schnittstelle eintragen. Alternativ vor dem Start KIONOV_ASTRA_PORT und KIONOV_ASTRA_MODEL setzen. Standardport ist 11434. Die Anwendung installiert oder lädt keine Modelle. Nur einen rein lokal rechnenden Dienst ohne Cloud-Weiterleitung verwenden.

Den aufgeklappten Kontext prüfen. Erst **Lokale KI anfragen** sendet Auftrag und Kontext per HTTP an 127.0.0.1. Der Client verwendet keinen Proxy und folgt keinen Weiterleitungen. Die Modellantwort darf eine Lagekorrektur aus den Kontrollpunkten, eine Prüfregel, die Trennung eines Treffers oder einen Themenentwurf vorschlagen. Messungen bleiben Aufgabe des Prüfkerns. Eingaben bearbeiten und **Geprüft übernehmen** wählen oder die Antwort verwerfen. Ein geänderter Stand sperrt die Anwendung des alten Vorschlags. Mit Strg+Z zurücknehmen. Abbruch verwirft eine Antwort, der Modellserver kann die Berechnung noch beenden.
