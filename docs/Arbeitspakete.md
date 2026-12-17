# Arbeitspakete für KIONOV.coordinate

**Aktueller Umsetzungsstand** · [Lokaler Ablauf für COORDINATE-01 bis 05, Testfälle und Grenzen](Fachmodelle.md). Der BCF-Dateiaustausch wurde mit dem unabhängigen Datenmodell von bcf-client geprüft. Die Abnahme mit realen Lieferungen und die Sichtkontrolle in einer zweiten BIM-Anwendung stehen aus.


Die folgenden Pakete beschreiben den geplanten Ausbau. Ein Paket bleibt offen, bis sein Abnahmekriterium an der integrierten Anwendung geprüft wurde.

## Zuerst umsetzen

Die Lagebezüge zweier echter Modellrevisionen prüfen und stabile Konfliktkennungen bilden. Dieselbe Kreuzung bei erneuter Lieferung wiederfinden und gegen den Sollabstand prüfen.

## COORDINATE-01 · Fachmodelle einpassen

Einheiten und Bezugspunkte anzeigen. Verschiebung und Drehung vor dem Prüflauf bestätigen.

**Abnahme**

Ein absichtlich um ein Geschoss verschobenes Modell verhindert die fachliche Auswertung, bis die Referenzpunkte übereinstimmen.

**Datenbezug**

PLAN · federation

## COORDINATE-02 · Geometrie prüfen

Überlappende Begrenzungsboxen nur als Vorauswahl nutzen. Exakte Schnitt- oder Distanzprüfung nachführen.

**Abnahme**

Bei einem rechtwinkligen Testkörper misst der Prüfkern 80 mm Überdeckung. Bloß berührende Flächen werden bei der Regel „positive Überdeckung“ nicht als Kollision gezählt.

**Datenbezug**

PLAN · federation

## COORDINATE-03 · Astra und Gruppierung

Drei räumlich nahe Treffer an LK-12 und UZ-04 zu K-017 bündeln. Jede Quelle einzeln auswählbar halten.

**Abnahme**

Der Beispielsatz liefert zwölf Treffer in sieben Gruppen. Alle zwölf Kennungen sind genau einmal vertreten. Ein zweiter räumlich getrennter Konflikt desselben Paares bleibt separat.

**Datenbezug**

PLAN · federation

## COORDINATE-04 · BCF-Rundlauf

Betreff, Kommentar, Modellverweise, Kamera, Auswahl und Bild exportieren. Mit einem unabhängigen Werkzeug öffnen und Rückmeldung importieren.

**Abnahme**

Die Rückmeldung landet über dieselbe Themenkennung in K-017. Wiederholter Import verdoppelt keinen Kommentar.

**Datenbezug**

PLAN · federation

## COORDINATE-05 · Nachprüfung

Alt und neu mit denselben Regeln abgleichen. Fehlende Geometrie als ungeklärten Fall führen.

**Abnahme**

Verschobener Kanal ohne Überschneidung erlaubt den Abschlussvorschlag. Fehlender Kanal bewirkt keine automatische Erledigung.

**Datenbezug**

PLAN · federation
