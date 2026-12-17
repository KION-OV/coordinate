# KIONOV.coordinate · BIM-Koordination

[Start](../README.md) · [PLAN und Astra](Anbindung.md) · [Ansichten](Design.md) · [Übergabe](../beispiele/uebergabe.json) · [Arbeitspakete](Arbeitspakete.md)

Interner Entwicklungsentwurf · 17.12.2026 · Die Bilder zeigen beabsichtigte Arbeitsschritte mit Beispieldaten.

> Dieses Dokument beschreibt das Produktziel. Den heute ausführbaren Umfang und die Grenzen der Entwicklungsversion zeigt die [Startanleitung](../README.md).

## Ziel und Nutzer

Das PLAN-Modell mit zwei verknüpften IFC-Fachmodellen prüfen und eine nachvollziehbare Konfliktliste erzeugen. Einen Vorgang als BCF austauschen und an einer neuen Lieferung wiedererkennen.

Die BIM-Koordination stellt Lieferungen zusammen. Fachplanende bearbeiten die zugewiesenen Konflikte in ihren eigenen Modellen. Die Koordination entscheidet über Abschluss und dokumentierte Ausnahmen.

## Entwurfsansicht

![Türkisfarbener Lüftungskanal und grauer Unterzug mit rot hervorgehobener Überschneidung und dem Vorgang K-017.](Bilder/KIONOV.coordinate.webp)

## Erste fachlich nutzbare Version

Desktop-Arbeitsbereich auf dem Anzeigekern von VIEW. Ein Prüfsatz mit geometrischen Überschneidungen und einem konfigurierbaren Mindestabstand für ausgewählte Klassen. Das lokale Prüfprotokoll funktioniert ohne CDE.

## Daten aus KIONOV.plan

### Übernehmen

Referenzmodell, Achsen, Lagebezug, Fachmodellstände der PLAN-Projektstruktur, Öffnungen und Elementbezüge.

### Fachdaten ergänzen

Fremdmodelle über eine von PLAN registrierte Referenz mit eigenem Hash ergänzen. COORDINATE führt Prüfregeln und Themen.

### Neue PLAN-Revision prüfen

Bei Änderungen der Lagebeziehung alle betroffenen Paare neu prüfen. Weder verschwundene IDs noch fehlende Disziplinen schließen einen Konflikt.

### An PLAN zurückgeben

BCF-Thema, Kamerablick und Vorschlag zur Konfliktbearbeitung am Bauteil.

Der Einstieg bindet federation an die PLAN-Revision. Die aktive Auswahl (LK-12, UZ-04) ist der Startpunkt der Ansicht. Den inhaltlichen Umfang legt der Fachauftrag fest. Der Quelldatensatz bleibt unverändert. Eine bestätigte Rückgabe erzeugt eine eigene PLAN-Operation.

## Gemeinsame Arbeit mit Astra

> Fasse alle Treffer zu diesem Kanal zusammen und bereite eine Rückfrage vor.

Astra veranlasst den Geometrievergleich, gruppiert Treffer nach Elementpaar und räumlichem Zusammenhang und bereitet den Vorgang vor. Die Geometrie entscheidet über den Messwert. Die Gruppe bleibt teilbar. Zuordnung, Text, Zuständigkeit und Vorschau sind vor Weitergabe editierbar.

### Korrektur im laufenden Auftrag

Wird LK-12 während des Laufs neu geliefert, bleibt das Ergebnis am alten Modellstand. Nur eine neue Prüfung kann den Vorschlag aktualisieren. Trennen einer Gruppe erhält alle Treffer und die bearbeiteten Kommentare.

### Arbeitsstände und Entscheidungsrechte

Treffer → gruppierter Entwurf → zugewiesen → Rückmeldung → nachgeprüft → geschlossen oder wieder offen. Fehlen Bauteile oder Modelle, lautet der Befund „nicht prüfbar“. Eine akzeptierte Ausnahme braucht Grund, Bezug und Geltungsdauer.

Auswahl und Vorschau funktionieren auch per Tastatur und ohne Sprachdienst. Astra meldet den Abschluss erst nach Rückgabe des Fachwerkzeugs. Abbruch, Konflikt, Fehler und gesperrte Ausgabe sind getrennte Zustände. Für Rechte, Freigaben, Rücknahme und Modellwechsel gilt der [gemeinsame Vertrag](Anbindung.md).

## Fachobjekte und Schnittstellen

| Objekt | Vorgeschlagene Felder |
|---|---|
| Federation | id, modelHashes, placements, units, controlPoints, approvedTransform |
| CheckRule | id, version, leftClasses, rightClasses, type, tolerance, unit |
| Hit | id, ruleVersion, pair, point, overlapOrDistance, geometryRefs, quality |
| Issue | id, bcfGuid, hits, assignee, state, viewpoint, history, exception |

runChecks(federationId, ruleSetHash) → runId, hits, skipped. draftTopic(hitIds, viewpoint) → BCF-Entwurf. Import und Export eines festgelegten BCF-XML-3.0-Profils zuerst lokal prüfen. Der CDE-Adapter ergänzt die Veröffentlichung.

## Umsetzungsreihenfolge und Abnahme

### COORDINATE-01 · Fachmodelle einpassen

Einheiten und Bezugspunkte anzeigen. Verschiebung und Drehung vor dem Prüflauf bestätigen.

**Abnahmetest**

Ein absichtlich um ein Geschoss verschobenes Modell verhindert die fachliche Auswertung, bis die Referenzpunkte übereinstimmen.

### COORDINATE-02 · Geometrie prüfen

Überlappende Begrenzungsboxen nur als Vorauswahl nutzen. Exakte Schnitt- oder Distanzprüfung nachführen.

**Abnahmetest**

Bei einem rechtwinkligen Testkörper misst der Prüfkern 80 mm Überdeckung. Bloß berührende Flächen werden bei der Regel „positive Überdeckung“ nicht als Kollision gezählt.

### COORDINATE-03 · Astra und Gruppierung

Drei räumlich nahe Treffer an LK-12 und UZ-04 zu K-017 bündeln. Jede Quelle einzeln auswählbar halten.

**Abnahmetest**

Der Beispielsatz liefert zwölf Treffer in sieben Gruppen. Alle zwölf Kennungen sind genau einmal vertreten. Ein zweiter räumlich getrennter Konflikt desselben Paares bleibt separat.

### COORDINATE-04 · BCF-Rundlauf

Betreff, Kommentar, Modellverweise, Kamera, Auswahl und Bild exportieren. Mit einem unabhängigen Werkzeug öffnen und Rückmeldung importieren.

**Abnahmetest**

Die Rückmeldung landet über dieselbe Themenkennung in K-017. Wiederholter Import verdoppelt keinen Kommentar.

### COORDINATE-05 · Nachprüfung

Alt und neu mit denselben Regeln abgleichen. Fehlende Geometrie als ungeklärten Fall führen.

**Abnahmetest**

Verschobener Kanal ohne Überschneidung erlaubt den Abschlussvorschlag. Fehlender Kanal bewirkt keine automatische Erledigung.

## Ansichten und Agentenaufträge

Die Bilder sind Zielbilder. Der erste Lieferumfang ist oben abgegrenzt. Auch spätere Funktionen sind hier visualisiert.

### [Konflikt K-017](Bilder/KIONOV.coordinate.webp)

**Konflikt K-017** · Achse C / 4 · Decke EG · Offen

> Fasse alle Treffer zu diesem Kanal zusammen und bereite eine Rückfrage vor.

Drei Treffer gehören zu derselben Kreuzung. Ich habe sie gebündelt und einen BCF‑Entwurf mit Blickpunkt für die Lüftungsplanung angelegt.

Nächste Handlung im Entwurf ist „Rückfrage prüfen“.

### [Prüfmatrix](Bilder/KIONOV.coordinate-matrix.webp)

**Tragwerk × Lüftung** · Prüflauf 08 · 3 Vorgänge

> Ordne die Treffer nach Fachmodellen. Lass mich die Gruppen korrigieren.

Ich habe zwölf Treffer zu sieben Vorgängen gebündelt. Sechs Treffer betreffen Tragwerk und Lüftung. Daraus sind drei getrennte Vorgänge entstanden.

Nächste Handlung im Entwurf ist „Gruppen bearbeiten“.

## Pilot und Ausbau

**Im Pilot messen**

Anteil richtig gebündelter Treffer, Anzahl verlorener Einzelbelege und Treffer mit falschem Abschluss. Der Pilot braucht getrennte Referenzfälle für verschwundene und gelöste Konflikte.

**Grenzen**

Keine automatische Leitungsverschiebung im Fremdmodell und keine technische Freigabe eines Durchbruchs durch Astra.

**Weitere Entwicklung**

Anschließend Durchbruchsfreigaben, fachliche Datenanforderungen, räumliche Zuständigkeiten und Prüfläufe auf neu eingegangenen CDE-Lieferungen ergänzen.
