# KIONOV.coordinate

[PLAN-Modell in 3D öffnen, schneiden und messen](docs/Ansicht3D.md)

**BIM-Koordination** · Entwicklungsstand 0.1.0

Zwei IFC-Fachmodelle am schreibgeschützten PLAN-Projekt ausrichten, Durchdringungen und Mindestabstände prüfen, Rückfragen als BCF 3.0 austauschen und neue Revisionen vergleichen.

**[Fachmodelle einpassen, prüfen und nachverfolgen](docs/Fachmodelle.md)** · Für ein eigenes Projekt mit Strg+O die .kplan öffnen. Unter Fachmodelle beide IFC-Dateien, Stände und Kontrollpunkte wählen. Für die getrennte Rechenprobe „+1 Geschoss“ wählen.

[Arbeitsablauf](#ausprobieren) · [Produktziel](docs/Produkt.md) · [Websitetext](docs/Website.md) · [Arbeitspakete](docs/Arbeitspakete.md) · [Design](docs/Design.md) · [PLAN und Astra](docs/Anbindung.md)

![Laufende Windows-Anwendung KIONOV.coordinate mit dem synthetischen Teststand](docs/Arbeitsplatz.png)

## Starten

Benötigt werden ein aktuelles stabiles Rust mit Cargo, ein C-Compiler für das mitgelieferte SQLite und eine grafische Umgebung mit OpenGL. Unter Windows ist eine vollständige MSVC- oder GNU-Werkzeugkette möglich. Unter Linux sind die Entwicklungsdateien der verwendeten X11- oder Wayland-Umgebung nötig.

```sh
git clone https://github.com/KION-OV/coordinate.git
cd coordinate
cargo run --locked
```

Der erste Build kann Pakete von crates.io laden. Mit vorhandenem Cargo-Cache lässt sich `--offline` ergänzen. Das Programm startet direkt mit Beispieldaten. Ein weiterer Checkout, ein Server und ein API-Schlüssel sind für diesen Stand entbehrlich.

## Ausprobieren

Am Ausgangspunkt beträgt die Überdeckung 80 mm. Mit 50 mm Zielabstand ergibt sich eine Absenkung von 130 mm. Klicke „Absenkung testen“. Die Überdeckung verschwindet, die Fuge misst 50 mm.

**Entwicklungsgrenze**

Der Übungsschnitt verwendet vereinfachte Quader. Die Prüfung kombiniert analytische Quader und IFC-Netze. Offene Netze erlauben eine Flächenmessung. Unvollständige Darstellungen bleiben sichtbar. Im Bereich Fachmodelle können berechtigte Personen IFC und BCF aus KIONOV.cde lesen und eine BCF-Revision nach Vorschau als Eingang einstellen. Freigabe und Publikation bleiben eigene Entscheidungen.

Der Schnitt nutzt lokale Regeln. Im Bereich Fachmodelle kann Astra zusätzlich ein lokales Sprachmodell ansprechen. Vorschläge lassen sich prüfen, bearbeiten, übernehmen und zurücknehmen. Der [Produktentwurf](docs/Produkt.md) beschreibt den geplanten Ausbau.

## Mit einem PLAN-Projekt arbeiten

Ziehe eine .kplan-Datei im Format 2 ins Fenster oder öffne sie über **Strg+O**. Beim Projektwechsel wird der gespeicherte Modellstand geprüft. In der Objektliste kannst du nach Art oder Kennung filtern, im Grundriss das Geschoss wechseln, zoomen und Bauteile auswählen. Unter **Projektstand** findest du „Objekte für die Koordination“. Ein Klick auf den Geschossnamen öffnet die entsprechende Ebene.

- **Strg+K** sucht Bereiche und Bauteile. Pfeiltasten wechseln den Treffer. Eingabe öffnet ihn, Esc führt zurück.
- **Strg+S** schreibt den Entwurf in eine neue JSON-Datei. Ein bestehender Dateiname wird abgewiesen. Zum Wiederöffnen zuerst denselben PLAN-Stand laden.
- **Strg+Z** und **Strg+Y** nehmen Änderungen zurück oder wiederholen sie. Im Textfeld gilt die lokale Textbearbeitung.
- **F1** öffnet die Hilfe. Bei schmalem Fenster liegen Auswahl und Astra unter **Details**.

Beispieldaten und reale Projekte bleiben getrennt. Der Import erschließt die gespeicherten Zeichenobjekte. Er liefert noch keine vollständige semantische Übergabe zwischen den Programmen.

## Entwickeln und prüfen

```sh
cargo fmt --all -- --check
cargo test --locked
cargo build --locked
cargo run --locked -- --check
cargo run --locked -- --check "Projekt.kplan"
cargo run --locked -- --capture Sichtprobe.png --size 1440x900
cargo run --locked -- --grat
```

`--check` gibt lokal eine JSON-Zusammenfassung aus. Bei echten Projekten kann sie Projektangaben enthalten. Für Screenshots einen freien Dateinamen wählen. `--grat` zeigt den App-Rahmen ohne zweite Wortmarke. Eine Integration in die Systemleiste wird dadurch nicht simuliert.

**Nächster konkreter Schritt**

Den Ablauf mit zwei echten Lieferungen und einem unabhängigen BCF-Programm abnehmen. Den Rückkanal mit einem aktiven PLAN-Auftrag und einem lokal installierten Modell im Einsatz prüfen.

Die [Entwicklungsanleitung](docs/Entwicklung.md) beschreibt die Codebereiche, den optionalen Windows-Build und die Testdaten. [Design.html](docs/Design.html) nach dem Klonen direkt im Browser öffnen. Die Galerie enthält den laufenden Arbeitsplatz und 2 Entwurfsansichten. Die Anzeige auf GitHub funktioniert über [Design.md](docs/Design.md).

## Lizenz

Für den [Quellcode von KIONOV.coordinate](https://github.com/KION-OV/coordinate) gilt die [GNU Affero General Public License](LICENSE) ausschließlich in Version 3 (`AGPL-3.0-only`). Die [gemeinsame 3D-Engine](https://github.com/KION-OV/ansicht3d) verwendet [dieselbe Lizenz](module/ansicht3d/LICENSE).

Für die mitgelieferten Schriften [Inter](assets/Inter-Lizenz.txt) und [Montserrat](assets/Montserrat-Lizenz.txt) sowie die [Lucide-Symbole](assets/Lucide-Lizenz.txt) gelten die jeweils verlinkten Lizenzen. Weitere Abhängigkeiten behalten ihre eigenen Lizenzen.
