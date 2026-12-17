# KIONOV.plan und Astra in KIONOV.coordinate

**Aktueller Umsetzungsstand** · [Lokaler Ablauf für COORDINATE-01 bis 05, Testfälle und Grenzen](Fachmodelle.md). Die Abnahme mit echten Lieferungen und einer zweiten BIM-Anwendung steht aus.


## Im aktuellen Programm

Der lokale Leser öffnet einen gespeicherten Stand im SQLite-Format 2. Die Verbindung ist schreibgeschützt. Header, Schema, Revision und SHA-256-Prüfwerte der Daten werden geprüft. Die Objektverweise müssen mit den Ebenen und den zugehörigen Wänden übereinstimmen. Ein fremdes Format, eine unvollständige Zuordnung oder beschädigte Prüfdaten führen zu einer Fehlermeldung. Der bisher geöffnete Stand bleibt verfügbar.

Je Ebene zeigt die Fachansicht „Objekte für die Koordination“. Grundlage sind die übernommenen Zeichenobjekte. Luftauslässe und Leuchten sind mögliche Prüfstellen. Die Anzeige macht keine Annahmen zu unbekannten fachlichen Eigenschaften.

Der Arbeitsentwurf im Format `kionov.fach/1` enthält Modul, Projekt, Revision, Prüfwert und Bearbeitungszustand. Ein anderer Quellstand wird beim Laden abgewiesen. Speichern verwendet einen neuen Namen und prüft das Ergebnis durch Wiederlesen. Die Quelle bleibt unverändert. Zwischenstände sind lokal. Eine Serververbindung ist nicht erforderlich.

## Beispiele und gemeinsame Übergabe

Die beiden eingecheckten JSON-Dateien enthalten ein synthetisches Modell und die erwartete Übergabe für dieses Modul. Sie sind Entwicklungsbeispiele und keine direkt in PLAN zu öffnenden Projektdateien.

- [Synthetischer Quellstand P27](../beispiele/PLAN-P27.json)
- [Auftrag und erwartetes Ergebnis](../beispiele/uebergabe.json)
- Modulkennung coordinate im Vertrag kionov.plan-handoff/1
- Fachaktion draftTopic mit Fokus auf LK-12, UZ-04

### Daten aus PLAN

Referenzmodell, Achsen, Lagebezug, Fachmodellstände der PLAN-Projektstruktur, Öffnungen und Elementbezüge.

### Fachdaten ergänzen

Fremdmodelle über eine von PLAN registrierte Referenz mit eigenem Hash ergänzen. COORDINATE führt Prüfregeln und Themen.

### Bei neuer Revision

Bei Änderungen der Lagebeziehung alle betroffenen Paare neu prüfen. Weder verschwundene IDs noch fehlende Disziplinen schließen einen Konflikt.

### Rückgabe an PLAN

BCF-Thema, Kamerablick und Vorschlag zur Konfliktbearbeitung am Bauteil.

## Astra anbinden

1. Für den gewählten Bereich nur zulässige Daten aus dem bestätigten Quellstand lesen. Den Umfang und fehlende Werte sichtbar machen.
2. Einen typisierten Auftrag mit Projekt, Revision, Prüfwert und eindeutiger Vorgangskennung erstellen. Den Auftrag fachlich validieren, bevor ein Werkzeug läuft.
3. Das Werkzeug erzeugt einen Entwurf mit Quellen und Annahmen. Änderungen am Quellstand während des Laufs führen zu einem sichtbaren Konflikt.
4. Betroffene Objekte markieren, die vorgeschlagene Änderung erklären und Korrekturen zulassen. Übernehmen und Rücknahme protokollieren.
5. Nur eine berechtigte Person entscheidet über die Weitergabe. Das Ergebnis muss erneut gegen den Ausgangsstand geprüft werden. Einen identischen Auftrag höchstens einmal anwenden.

Der Übungsschnitt verwendet lokale Regeln aus [fach.rs](../src/fach.rs). Für die Fachmodelle gibt es den [lokalen KI-Client](../src/astra.rs) sowie den [PLAN-Registeradapter](../src/planauftrag.rs). Einrichtung, Rechte und Rückgabe sind im [Arbeitsablauf](Fachmodelle.md) beschrieben.
