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
2. Unter **Fachmodelle → IFC-Dateien und PLAN-Geometrie** die beiden PLAN-Kontrollpunkte in Metern eingeben, jeweils drei Zahlen mit Leerzeichen. Zwei echte IFC- oder IFCZIP-Dateien auswählen. Ein IFCZIP enthält genau eine STEP-Datei. Für jedes Modell eine stabile Kennung, die Revision und die zugehörigen Kontrollpunkte angeben. Zulässig sind STEP-Referenzen wie #41 oder frei eingegebene Projektkoordinaten in Metern. Bei manuellen Angaben liegt die Zuordnung der Marken zur Geometrie bei der koordinierenden Person.
3. Unter **Geschosse, Öffnungen und Bauteile ergänzen** die PLAN-Maße kontrollieren. Die Höhe bezieht sich auf OK Fertigfußboden am Bezugsgeschoss mit dem gespeicherten Versatz. Je Schritt nach oben zählen die lichte Höhe unten und die Dicke der oberen Platte einschließlich Aufbau. Für Untergeschosse läuft die Berechnung umgekehrt. Die Prüfung umfasst Wandteile neben und über Tür- und Fensteröffnungen, Geschossplatten und Bodenaufbauten mit Treppenlöchern sowie die Dachplatte. Die Klassen heißen WAND, SLAB und COVERING. Platten und Aufbauten ohne Originalkennung bleiben offen. Treppen und Türen verwenden ihre ursprünglichen PLAN-Kennungen.

   Fehlende Geschosshöhen in Metern ergänzen. Für eine lokale Korrektur der Öffnung Anfang und Ende entlang der Wandachse sowie Unter- und Oberkante relativ zur Wandbasis eintragen, alle vier Maße in Metern. Lokale Angaben haben Vorrang. Leeren stellt die Quelldaten wieder her. Ein expliziter Vollkörper mit sechs Zahlen (Minimum und Maximum in XYZ) ersetzt die Geometrie eines Einzelobjekts. Änderungen der PLAN-Höhen eines geprüften Bauteils erscheinen im Vorgangsverlauf.
4. **Lieferung einlesen und abgleichen**. Namen und Dateiprüfwerte kontrollieren. Die Anwendung zeigt den Umfang und die ausgelassenen Darstellungen je Modell. Der direkte Import unterstützt je Datei bis 256 MB. Die Z-Drehung ist in Grad frei wählbar. Aus den beiden Kontrollpunkten kann Astra Drehung und Verschiebung berechnen. In der Lagevorschau die projizierten Hüllkonturen und Kontrollpunkte im Grundriss und in XZ abgleichen. Bei einer erneuten Lieferung kann die zuletzt bestätigte Verschiebung und Drehung über „Lage aus …“ übernommen werden. Die Bestätigung erfolgt pro Modell. Angezeigte Geometrie oder Zoom beeinflussen den Prüfstand nicht.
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

Der STEP-Leser wertet IFC4 und IFC2X3 mit SI-Längeneinheiten m und mm aus. Bei achsparallelen IFCBLOCK und geraden IFCEXTRUDEDAREASOLID mit Rechteckprofil misst der Kern analytisch. Bei anderen Formen löst IFC-Lite die Geometrie als Dreiecksnetz auf. Die Anwendung rechnet die ausgegebenen Scheitelpunkte in IFC-Projektkoordinaten mit Z nach oben zurück. Das Prüfergebnis bezieht sich bei gekrümmten Formen auf die tessellierte Geometrie. Getrennte Teilkörper eines Produkts werden nach verbundenen Dreiecken getrennt und über dieselbe GlobalId nachverfolgt. Eingeschlossene Schalen werden gemeinsam betrachtet. Nicht aufgelöste Darstellungen, fehlende Körper und Diagnosen des IFC-Kerns stehen unter **Quellen und offene Geometrie** und im Prüfprotokoll. Die Vollständigkeit fremder Modellinhalte muss anhand der Originale kontrolliert werden.

Bei einem offenen Netz misst der Kern den Abstand der vorhandenen Flächen. Ein Kontakt wird ausdrücklich als ungeklärt ausgewiesen. Es gibt keine erfundene Volumenaussage. Fällt ein Körper weg, ändert sich die Zahl der zugehörigen Teile oder ist die Geometrie unvollständig, bleibt der Abschluss offen. Berührt eine vollständig geschlossene Geometrie eine andere ohne Eindringung, wird bei Mindestabstand null kein Konflikt angelegt.

Ein räumlicher Index über die Bauteile begrenzt die Kandidaten. Frühere Konfliktpaare werden unabhängig von der aktuellen Entfernung erneut gemessen. Ein zweiter räumlicher Index arbeitet auf Dreiecken. Der Geometriekern prüft Dreiecke, Kantenabstände und das Innere geschlossener Körper. Für Netzkonflikte wird eine Durchdringung ohne numerische Eindringtiefe ausgewiesen. Für getrennte Körper wird der Abstand gemessen. Bei Quadern nennt die Überdeckung die kleinste gemeinsame Achslänge. Berührung allein zählt bei 0 mm als frei. Rechenzeit und Speicher hängen von der Komplexität ab. Für mehr als 50.000 Treffer den Prüfsatz eingrenzen.

Leere Klassenfelder lassen alle erkannten Klassen zu. Zwei Namen wie IFCBEAM und IFCDUCTSEGMENT begrenzen die Prüfung unabhängig von der Reihenfolge. Bauteilpaar, Modellnamen und Nähe zum ersten Treffer einer Gruppe (800 mm) bestimmen die Zuordnung. Das ist eine lokale Regel. Verschobene oder mehrdeutige Kreuzungen und manuell getrennte Gruppen müssen kontrolliert werden. Bei fehlender Disziplin ist keine neue vollständige Lieferung möglich. Ein verschwundenes Objekt erlaubt keinen Abschluss.

## KIONOV.cde und Benutzerwechsel

**KIONOV.cde · Fachprüfung** bietet einen direkten Zugang zum Projektdienst für persönliche Schlüssel. Adresse ohne Pfad angeben, über HTTPS oder lokal über http://127.0.0.1:8971. Für HTTPS prüft die TLS-Bibliothek des Betriebssystems das Serverzertifikat anhand des lokalen Vertrauensspeichers. Schlüssel und Sitzung bleiben außerhalb des Fachentwurfs. Das Eingabefeld verdeckt den Schlüssel. Die Anwendung folgt keinen Weiterleitungen und sendet ihn nur an die eingegebene Dienstadresse. Für einen reinen OIDC-Zugang ist ein eigener Desktop-Anmeldeweg erforderlich.

- **Projekte abrufen** und das Projekt auswählen. Dienst, Benutzer, Fachprüfungszweck, PLAN-Bezug und Blatt kontrollieren. Bei fehlendem PLAN-Bezug die Zuordnung vor der Lieferung selbst prüfen. IFC und IFCZIP sind als Fachmodelle nur mit gültigem Fachstand auswählbar. Das Register kann durch erneute Projektauswahl aktualisiert werden.
- **Als Modell 1** oder **Als Modell 2** übernimmt Blattnummer und Revisionsbezeichnung. Wie bei lokalen Modellen die Kontrollpunkte ergänzen. Beim Einlesen werden Original, Metadaten und SHA-256 verglichen. Das CDE-Limit je Datei beträgt 32 MiB. Bei einer neuen Revision den aktuellen Stand erneut auswählen. Ein rückgezogener oder unzugänglicher Stand sperrt den neuen Lauf und die Ausgabe.
- Für eine Rückmeldung unter **Eigene Rückmeldung** Namen und Kommentar eintragen und übernehmen. Der Name im BCF-Kommentar ist eine Angabe der bearbeitenden Person. Der CDE-Dienst protokolliert die tatsächlich angemeldete Identität separat.
- Für die Übergabe einen offenen Vorgang wählen und die Rückfrage prüfen. Im CDE-Bereich ein vorhandenes Fachprüfungsblatt, eine neue Revisionskennung und **Vorschau** wählen. Nur **BCF jetzt in CDE einstellen** löst die Übertragung aus. Vor der Übertragung werden Bearbeitungsstand, Benutzer, Berechtigung und Registerversion verglichen. Anschließend wird die Revision mit ihrem Dateihash im Register zurückgelesen. Eine Freigabe, Publikation oder Benachrichtigung gehört nicht zu diesem Vorgang. Eine lokale Rücknahme entfernt keine bereits eingestellte CDE-Revision.
- Mit **Abmelden** die persönliche Sitzung beenden. Vor einer Weitergabe des Arbeitsplatzes den Entwurf sichern und schließen. Lokale Dateien enthalten vertrauliche Daten. Zugriff darauf über das Betriebssystem schützen. Unter dem anderen Benutzer den passenden PLAN-Stand und Fachentwurf öffnen und mit eigenem Schlüssel anmelden. **Antwort lesen** übernimmt bekannte Themen samt neuen Kommentaren. Das gilt auch für ein Paket mit mehreren bekannten Themen. Ein fremdes Thema oder ein widersprüchlicher Kommentar stoppt die gesamte Übernahme. Aus einer Antwort folgt keine automatische Erledigung.

## Rückgabe an PLAN

Einen Auftrag in PLAN unter **Baustelle → Fachmodule** erteilen. In coordinate mit **PLAN-Auftrag verknüpfen** bewusst auswählen. Der gemeinsame [Registeradapter](../src/planauftrag.rs) liest den Auftrag im aktuellen Benutzerkonto. Der Auftrag bleibt an Projekt, Modell, angezeigte Revision, Revisionsprüfwert und Operation gebunden. Die Fokusobjekte müssen eindeutig zum gewählten Paar gehören. Der JSON-Import einer Lieferung allein erteilt keine Berechtigung.

Nach Prüfung Betreff und Rückfrage ergänzen. Ein neues .json-Ziel und **PLAN-Entwurf prüfen und speichern** erzeugen request und result mit coordination.topicDraft, baseRevision, undoRef und payload. Die Anwendung liest die Quelle erneut und gleicht den Auftrag unmittelbar vor der Ausgabe ab. Ein zurückgezogener Auftrag sperrt die Rückgabe. Die lokale Arbeit und BCF bleiben unabhängig davon möglich. Geänderte Inhalte unter einer bereits im Entwurf gespeicherten operationId werden abgewiesen. Die Datei wird in PLAN separat geprüft und übernommen. Keine automatische Freigabe oder Veröffentlichung.

Im Beispiel stammt der Auftrag aus [uebergabe.json](../beispiele/uebergabe.json). Die Beispieldaten tragen fixtureOnly im payload.

## Astra mit einem lokalen Sprachmodell

Im Bereich **Fachmodelle** direkt in der rechten Leiste schreiben, etwa „Für den Freiraum brauche ich jetzt acht Zentimeter.“ Mit Eingabe abschicken, mit Umschalt+Eingabe umbrechen. Bei einer Rückfrage einfach im selben Feld antworten. Korrekturen können sich auf den vorherigen Vorschlag beziehen. Die letzten zehn Gesprächsbeiträge werden in der Sitzung gehalten. **Gespräch zurücksetzen** löscht den Bezug. Bei einem Projektwechsel beginnt ein neues Gespräch.

Astra kann Treffer über Geschoss, Bauteil und Klassen suchen. Das Ergebnis bezieht sich auf den aktuellen Prüflauf. Für das Geschoss zählt die Höhe des Messpunkts. Die Übersicht fasst identische Bauteilkennungen eines Modells zusammen. Die Zugehörigkeit verschiedener Kanalstücke zu einem Strang lässt sich daraus nicht ableiten. **Auswahl anzeigen** filtert die Liste, **Alle** hebt den Filter auf. Die Vorgänge bleiben einzeln erhalten. KI-Auskünfte sind anhand der Messbelege zu prüfen.


Ohne Modell stehen die gekennzeichneten Regelvorschläge bereit. Für KI unter **Fachmodelle → Astra → KI auf diesem Rechner** den Port und Namen eines bereits lokal bereitgestellten Modells mit OpenAI-kompatibler Chat-Completions-Schnittstelle eintragen. Alternativ vor dem Start KIONOV_ASTRA_PORT und KIONOV_ASTRA_MODEL setzen. Alternativ werden KIONOV_LLM_PORT und KIONOV_LLM_MODEL berücksichtigt. Ohne Vorgabe ist das lokale Modell grat am Port 18473 ausgewählt. Über **Lokale Modelle anzeigen** kann die Modellauswahl des Servers abgerufen werden. Die Anwendung installiert oder lädt keine Modelle. Nur einen rein lokal rechnenden Dienst ohne Cloud-Weiterleitung verwenden.

Für Grat auf diesem Rechner den Port `18473` und das Modell `grat` wählen. **Nur Rückfrage zum aktiven Vorgang** begrenzt die KI auf einen Themenentwurf. Sie erhält den Auftrag, den Beispielhinweis, Betreff, bisherige Frage, Zuständigkeit, Trefferzahl und bis zu sechs Messungen mit Bauteilkennungen. Bei mehr Treffern die übrigen Befunde vor der Übernahme gesondert prüfen. Die bestehende Zuständigkeit bleibt erhalten. Der Server muss in diesem Modus JSON-Antworten unterstützen. Die Anwendung fordert kurze Antworten mit ausgeschaltetem Thinking an. Falls die Anfrage scheitert, bleiben die lokalen Regeln separat nutzbar.

Den aufgeklappten Kontext prüfen. Erst **Astra fragen** sendet Auftrag und Kontext per HTTP an 127.0.0.1. Der Client verwendet keinen Proxy und folgt keinen Weiterleitungen. Die Modellantwort darf eine Lagekorrektur aus den Kontrollpunkten, eine Prüfregel, die Trennung eines Treffers, die Auswahl eines bestehenden Vorgangs, einen Prüflauf oder einen Themenentwurf vorschlagen. Der Prüflauf startet erst nach Übernahme mit den tatsächlich bestätigten Referenzen und Regeln. Messungen bleiben Aufgabe des Prüfkerns. Eingaben bearbeiten und **Geprüft übernehmen** wählen oder die Antwort verwerfen. Ein geänderter Stand sperrt die Anwendung des alten Vorschlags. Mit Strg+Z zurücknehmen. Abbruch verwirft eine Antwort, der Modellserver kann die Berechnung noch beenden.

## Treppen und Türen

Im Grundriss zeigt die Treppe die Aufstiegsrichtung und die einzelnen Stufen. Die Öffnung liegt in der oberen Geschossplatte. Die Klasse **STAIR** prüft Trittstufen, Setzstufen, Austritt und beide Wangen entsprechend der PLAN-IFC-Geometrie. Maßgeblich sind die beiden fertigen Fußbodenhöhen, Laufachse, Breite und Steigungszahl. Die Geometrie zwischen den Teilkörpern bleibt frei. Für Treppen ohne zugeordnetes Originaltoken oder fehlende Höhen erscheint eine Auslassung.

Der Türanschlag liegt am ersten Endpunkt. Der Grundriss zeigt den Öffnungsbogen gemäß PLAN. Die Prüfklassen lassen sich in der Prüfregel einzeln wählen.

- **DOORFRAME** prüft beide Pfosten und den oberen Riegel.
- **DOORLEAF** prüft das geschlossene Blatt gemäß PLAN-IFC-Export.
- **DOORSWING** prüft den CAD-Viertelkreis bis zur Blattoberkante. Orange kennzeichnet die mögliche Behinderung der Türbewegung. Der Kreisbogen wird durch Sehnen angenähert.

Die Prüfung vergleicht ausschließlich verschiedene Modelle. Anschlüsse innerhalb von PLAN und die eigenen Teilkörper erzeugen keine gegenseitigen Treffer. Pro Tür bleiben Zarge, Blatt und Bewegungsbereich getrennte Vorgänge. Ein manueller Vollkörper ersetzt die entsprechenden abgeleiteten Körper. Die Grundrissansicht zeigt die unveränderte PLAN-Quelle. Lokale Korrekturen sind in der Fachprüfung wirksam.

Die Teilbezeichnung steht im Treffer, im Prüfprotokoll und in der BCF-Beschreibung. Der BCF-Blickpunkt verweist auf das zugehörige PLAN-Objekt. Der IFC-Export beschreibt eine Modellgeometrie. Beschläge und reale Produktmaße sind damit nicht nachgewiesen.

## Geländer und zusätzliche Aufbauten

Unter **Fachmodelle → IFC-Dateien und PLAN-Geometrie → Geländer und Aufbauten** eine Ergänzung anlegen. Das Bezugsobjekt, eine Bezeichnung und den Maßbeleg mit Lieferstand angeben. Für jede gerade Teilstrecke einen eigenen Eintrag verwenden.

- **Handlauf** oder **Geneigtes Profil** benötigt die Mittelpunkte der beiden Oberkanten als X Y Z in Projektmetern und den rechteckigen Querschnitt als Breite und vertikale Höhe in mm.
- **Geländer mit Pfosten** ergänzt quadratische Pfosten. Gesamthöhe ab Pfostenfuß, Pfostenbreite und maximalen Achsabstand in mm eingeben. Die Aufteilung erfolgt gleichmäßig entlang der Grundrissstrecke einschließlich beider Enden. Nur für diese Bauweise verwenden.
- **Aufbau als Quader** benötigt das kleinste und größte XYZ in Projektmetern.

Grundriss und Höhenansicht prüfen, den Bezug bestätigen und die Lieferung erneut einlesen. Die Ergänzung bleibt im lokalen Fachentwurf. Strg+S speichert auch noch offene Eingaben. Beim Wiederöffnen dieselbe PLAN-Datei verwenden. Änderungen und eine neue PLAN-Revision erfordern eine erneute Bestätigung. Entfernen löscht nur die lokale Ergänzung. Der Prüfbericht enthält die Eingaben, der BCF-Befund die Kennung des Originalobjekts und den Maßbeleg.

PLAN liefert bei Podesttreppen der Formen L und U gegebenenfalls ein aktives Geländer mit eigener Kennung. Der Import verwendet die Stufen, das Podest, den geneigten Handlauf und die Pfosten entsprechend der PLAN-IFC-Geometrie. Freie Platten und Dachflächen berücksichtigen Öffnungen, Neigung und First. Kellerplatte, Kellerwand und Dachabschluss werden getrennt geprüft. Bei geraden Treppen ohne Geländerbeleg wird die Lücke im Prüfumfang ausgewiesen. Fehlende Aufbauten nicht als freie Fläche bewerten.

**Prüfbare Klassen einsetzen** zeigt die tatsächlich geladenen Klassen. HANDRAIL bezeichnet Handläufe, RAILING Pfosten, BUILDUP manuelle Profile und Quader, TURNSTAIR die Podesttreppe, FREEPLATE freie Platten und ROOF Dachkörper. Fremde IFC-Modelle behalten ihre IFC-Klassen. Der Sollabstand gilt zwischen den ausgewählten Klassen verschiedener Modelle in beiden Richtungen. Exakt erreichter Sollabstand genügt. Bei 0 mm zählt nur positive Durchdringung geschlossener Körper. Offene Flächen erlauben keinen Volumennachweis.

## Freie Keller, Giebel und Gründungen

Unter **Fachmodelle → Freie PLAN-Baukörper** nach dem Einlesen den Höhenbezug, die Originalkennung, Aussparungen und die einzelnen Prüfkörper kontrollieren. Die Vorschau zeigt Grundriss und Höhenansicht. Die gleiche Zuordnung steht im JSON-Prüfprotokoll unter `volumeInventory`. Die Klassen sind getrennt wählbar.

- **BASEMENTSLAB** und **BASEMENTWALL** gehören zum selben freien Keller. Seine negative Kote gilt ab Projektnull. Er erzeugt kein zusätzliches reguläres Geschoss. Die Platte liegt unterhalb der Kote, die umlaufende Wand reicht bis zur lichten Höhe. Die Wandstärke bestimmt den inneren Umriss. Der Innenraum bleibt frei. Die Aussparungen gehören ausschließlich zur Kellerplatte und müssen innerhalb des inneren Umrisses liegen.
- **GABLE** ist der Giebel einschließlich Dachrand am oberen Geschoss. Er verwendet die Kennung des freien Satteldachs **ROOF** und den Umriss der regulären Dachplatte. Die äußere Hälfte der Wand beginnt an der Plattenunterseite, die innere an ihrer Oberseite. Die Wand endet unter beiden Dachflächen am tatsächlich angegebenen First. Dachöffnungen, die den Wandring schneiden, sperren die Lieferung.
- **FOOTING** bezeichnet Einzelfundamente und Streifen einschließlich Abtreppungen. Ihre Oberseite folgt dem verknüpften Fertigfußboden oder der Unterseite der zugeordneten regulären oder freien Platte abzüglich des gespeicherten Abstands. Eine als Gründung markierte Platte wird nur einmal geprüft.

Die Zuordnung folgt dem PLAN-Stand `c419123`. Fehlende Maße bleiben im Prüfumfang sichtbar. So kann etwa eine bekannte Kellerplatte ohne belegte lichte Höhe geprüft werden, während die Kellerwand offen bleibt. Widersprüchliche Bezüge oder sich schneidende Konturen in PLAN korrigieren und die neue Revision einlesen. Über **Geländer und Aufbauten** lassen sich belegte Einzelteile lokal ergänzen. Möbelgeometrie und optionale Ausbaudetails ohne eigenen Objektbezug werden nicht automatisch als Vollkörper angenommen. Solche offenen Angaben sind keine Bestätigung der Kollisionsfreiheit.

## Möbel, Ausbau und Objektwechsel ab PLAN 556cd13

Die Klasse FURNITURE prüft die Teilkörper der 18 einfachen PLAN-Katalogfamilien sowie Bretter und Kaufmodule der Werkstatt in Projektkoordinaten. Ein Regal bleibt zwischen den Böden frei. Die Geometrie entspricht der PLAN-Darstellung und ist kein Herstelleraufmaß. Für parametrische Bibliotheksmodelle mit eigenem Asset fehlen die Detailnetze. Hier belegte Teile unter **Geländer und Aufbauten** am Möbel ergänzen oder die Geometrie über ein IFC-Fachmodell prüfen. Unter **Möbel · Geschossbezug prüfen** lässt sich ein fehlender oder fehlerhafter Bezug durch Wahl eines PLAN-Geschosses berichtigen. Nach einem Revisionswechsel den Bezug neu bestätigen oder wieder PLAN verwenden.

Gaubendach und Dachfenster übernehmen die vertikalen Schnittdicken aus PLAN. Die Podestoberkante liegt wie in der PLAN-Darstellung 2 mm über dem Fußboden. Separate Schichtanteile der Ausbaukonfiguration erhalten keinen zusätzlichen Vollkörper. Die Prüfung umfasst keine Kopfhöhenfreigabe.

BIM-12 liest die Decken aus dem nach Kennung geordneten Verzeichnis im Projektkopf. Die Schichten folgen der Unterkante über OK FFB, den darunterliegenden Gefällen und den jeweiligen Randversätzen. Eine Öffnung wirkt nur in den angegebenen Schichten oder bei fehlender Auswahl durchgehend. Öffnungen mit Randkontakt, Überschneidungen und nicht geschlossene Netze bleiben zur Klärung offen. Ein Randstreifen verkürzt die Schicht, der Streifen selbst hat keinen separaten Körper. Ohne PLAN-Token steht die lokale Fachreferenz `local:<Projekt>/decke/<id>` im Bericht und in BCF. Geschossplatten und zusätzliche Decken bleiben eigenständige Objekte. Physisch deckungsgleich geplante, separat modellierte Elemente vor der Prüfung im Quellmodell klären.

BIM-10 ersetzt bei vorhandener Wandform die einfache Wand. Die Achse wird bei Krümmung mit bis zu 0,25 mm Stich je Sehne diskretisiert. Neigung, veränderliche Höhe und Dicke sowie beidseitige Laibungen gehen in die Teilkörper ein. Überlappende Laibungen und Türteile in Profilwänden benötigen eine ergänzende Geometrie. Ein lokaler Wandvollkörper ersetzt auch die Öffnungen. Für differenzierte Geometrie einzelne belegte Aufbauten ergänzen.

Bei neuer Lieferung den vorherigen Entwurf übernehmen, die gleichen Modellnamen wählen, Dateien einlesen und die Lage bestätigen. **Vor der ersten Prüfung** unter **fehlende Objektbezüge** die Ersatzkennung suchen, Lage und Klasse vergleichen und die Zuordnung begründen. Die Zuordnung gilt für die bisherigen Vorgänge dieses Objekts. Bis zur Prüfung lassen sich vorgemerkte Bezüge zurücksetzen. Bereits anderweitig verknüpfte Ziele werden gesperrt. Der Prüflauf misst erneut. Bei gleicher Rolle und einer Lageänderung bis 800 mm bleibt die Themenkennung erhalten. Die BCF-Antwort zum alten Thema bleibt damit zuordenbar. Der Prüfbericht trennt aktuelle Bezüge und historische Belege. Fehlende IFC-GlobalIds erhalten einen ausdrücklich lokalen Bezug aus Datei-Prüfwert und STEP-Nummer. Dieser muss bei einer geänderten Datei neu zugeordnet werden. Doppelte GlobalIds sperren die Lieferung.


## Dachanschlüsse und Ausbaumaße

Bei einer Wand mit Dachbindung verwendet COORDINATE den Wandtoken aus BIM-10 und das referenzierte freie Dach. Die Höhe ergibt sich aus dem Schnitt jeder Wandseite mit der Dachunterseite abzüglich der vertikalen Anschlussfuge. Die Dachstärke wird senkrecht zur geneigten Fläche gemessen, die vertikale Höhe daher durch den Kosinus der Neigung geteilt. Die Wandneigung verschiebt die Lage des Schnittpunkts. Bei einer gekrümmten Wand wird die Anschlussfläche in Abschnitten von höchstens 25 mm auf Dachrand, Öffnungen und First geprüft.

PLAN 556cd13 lässt beim Anlegen einer Kopfbindung nur ein Dach ohne Ausschnitte zu. COORDINATE kann bei vorhandener Bindung zusätzlich prüfen, ob entfernte Öffnungen den Anschluss frei lassen. Diese lokale Prüfung ist im Bauteil vermerkt. Bei Firstwechsel, Randkontakt, Überschneidung mit einem Ausschnitt oder widersprüchlichem Profil bleibt die Wand ungeprüft. Die Meldung unter **Quellen und offene Geometrie** nennt den Grund. Die Wand in PLAN teilen oder korrigieren und die Revision neu laden. Die tatsächlichen Ausschnitte bleiben im Dachkörper frei.

Für die Dachfenster nimmt die Anwendung die vertikalen 35 mm aus dem PLAN-Schnitt, für das geneigte Gaubendach 90 mm. Diese Werte beschreiben die PLAN-Geometrie. Herstellerprofile oder der innere Aufbau einer Verglasung lassen sich daraus nicht ableiten. Die Gaubenöffnung wird unter dem Dach nicht verfüllt. Die Wangen und die Front werden entlang der Außengeometrie nach innen aufgebaut.

1. Unter **Dachmaße und Podest** die fehlenden Angaben in mm mit Maßnachweis ergänzen. Für Wangen gilt die eingegebene Stärke je Seite. Das Podest wird von oben nach unten aufgebaut. Bei fehlender Dachstärke oder Anschlussfuge wird dafür ebenfalls ein Feld angeboten.
2. Jedes Maß für die aktuelle Revision bestätigen. Ohne belegte Stärke bleiben Wangen, Front und Podest als offene Flächen sichtbar. Ohne Dachstärke oder Fugenmaß bleibt der betroffene Anschluss ungeprüft.
3. Lieferung einlesen, Vorschau unter **PLAN-Baukörper, Möbel und Decken** prüfen und Lage bestätigen. Der Prüflauf berücksichtigt die Klassen WAND, ROOF, ROOFLIGHT, DORMER und LANDING. Der JSON-Bericht enthält die lokalen Maße und Quellen. Im BCF stehen der Quellbezug, die Messung und bei Dachaufbauten die Kennung der Öffnung.
4. Übernommene Maße bei einer neuen Revision erneut prüfen und bestätigen oder entfernen. Die bisherige Ergänzungsliste bleibt erhalten. Bei einem anderen Ausschnitt entsteht ein eigener Befund. Ein Rücklauf über dieselbe BCF-Themenkennung bleibt dem bisherigen Vorgang zugeordnet.
