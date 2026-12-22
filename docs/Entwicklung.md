# Entwicklung von KIONOV.coordinate

**Aktueller Umsetzungsstand** · [Lokaler Ablauf für COORDINATE-01 bis 05, Testfälle und Grenzen](Fachmodelle.md). Die Abnahme mit echten Lieferungen und einer zweiten BIM-Anwendung steht aus.


Der eigenständige Einstieg liegt im Wurzelverzeichnis. Änderungen am Vorgängerprojekt sind für den Build nicht erforderlich.

## Herkunft

Aus [KIONOV.plan](https://github.com/KION-OV/KIONOV.plan/tree/main/Plan-Rust) (ursprünglicher Stand `bf3fb6e`) wurden die nativen Marken- und Navigationselemente, die Grundlage der SQLite-Leseschicht, eingebettete Schriften und Symbole sowie der optionale Zig-Adapter übernommen und angepasst. Die Arbeitsfläche, die Fachlogik, der Entwurfsspeicher und die anwendungsspezifischen Tests liegen in diesem Repository. Maßgeblich für neue Oberflächen ist [KIONOV Apps 1.1](../KIONOV-Design/Standard.md).

## Code lesen

| Datei | Aufgabe |
|---|---|
| [main.rs](../src/main.rs) | Programmstart, Kommandozeile, lokale Sichtprobe |
| [app.rs](../src/app.rs) | Arbeitsbereich, Suche, KI-Agent, Tastatur, Verlauf und Wechsel des Modells |
| [design.rs](../src/design.rs) und [anzeige.rs](../src/anzeige.rs) | Schriften, Menü, Symbole, Farben, Kennzahlen und Zeichenflächen |
| [profil.rs](../src/profil.rs) | Identität und Einstiegstexte von KIONOV.coordinate |
| [lieferung.rs](../src/lieferung.rs) und [lauf.rs](../src/lauf.rs) | Direkte Dateiauswahl, lokale Maße, Öffnungen und abbrechbarer Prüflauf |
| [cde.rs](../src/cde.rs) und [index.rs](../src/index.rs) | Persönlicher CDE-Zugang, BCF-Eingang und räumliche Vorauswahl |
| [geometrie.rs](../src/geometrie.rs) | Dreiecksabstand, Kanten, Innenraum und räumliche Vorauswahl |
| [astra.rs](../src/astra.rs) und [planauftrag.rs](../src/planauftrag.rs) | Lokale KI-Werkzeuge und persönliches PLAN-Auftragsregister |
| [koord.rs](../src/koord.rs) und [ifc.rs](../src/ifc.rs) | Lieferung, Bezüge, IFC4-Teilmenge und Transformation |
| [pruefung.rs](../src/pruefung.rs) und [arbeitsplatz.rs](../src/arbeitsplatz.rs) | Abstand, Gruppierung, Nachprüfung und Bedienung |
| [bcf.rs](../src/bcf.rs) und [faelle.rs](../src/faelle.rs) | BCF 3.0 und synthetische Fachfälle |
| [fach.rs](../src/fach.rs) | Fachzustand, Eingabeprüfung, lokaler Vorschlag und Arbeitsfläche |
| [auswertung.rs](../src/auswertung.rs) | Objekte für die Koordination |
| [kplan.rs](../src/kplan.rs) und [plan.rs](../src/plan.rs) | SQLite-Leser, Inhaltsprüfung, Typzuordnung und Ebenen |
| [ansicht.rs](../src/ansicht.rs) | Grundriss, Objektliste, Filter, Zoom und Auswahl |
| [entwurf.rs](../src/entwurf.rs) | Eigenes JSON-Format mit Versions- und Projektbindung |

## Windows

Mit vollständigem Rust- und C-Werkzeugsatz funktionieren die Cargo-Befehle aus der [Startanleitung](../README.md). Alternativ reicht in PowerShell `./Bauen.ps1 test`, anschließend `./Bauen.ps1 start`. Der Schalter `-Offline` setzt einen vorbereiteten Cargo-Cache voraus.

Ein vorhandener Satz Windows-GNU-Werkzeuge kann über `-Werkzeuge` oder die Prozessvariable `KIONOV_RUST_TOOLS` angegeben werden. Dazu gehören die Toolchain `stable-x86_64-pc-windows-gnu`, die Binutils in `ucrt64/bin`, Zig in `zig/ziglang/zig.exe` und die Adapter `kplan-cc.exe` und `kplan-ar.exe` im Werkzeugverzeichnis. Beide Adapter verwenden den Quelltext [zig.rs](../Werkzeuge/zig.rs). Das Skript setzt die benötigten Prozessvariablen für einen Aufruf und stellt sie anschließend zurück. Dieser Weg ist optional.

## Lokale Tests

Die Tests legen eine kleine synthetische SQLite-Datei für den Import an und prüfen auch Fehlerfälle. Dazu kommen die fachliche Rechen- oder Eingabeprobe, die Gruppierung nach Geschoss, der Entwurfswechsel, die Suche sowie die Navigation mit mehreren Fensterbreiten. Ein Entwurf wird nach dem Schreiben neu eingelesen. Eine fremde Revision darf ihn nicht übernehmen.

Zum Prüfen im Fenster das Menü wechseln, eine leere Suche testen, eine Kennung wählen, eine Notiz ändern und einen Projektwechsel abbrechen. Die Änderung muss erhalten bleiben. Entwurf als neue Datei speichern, erneut öffnen und das Originalprojekt auf identischen Inhalt prüfen. Die Statuszeile unterscheidet Beispiel und schreibgeschützte Quelle.

Die Sichtprobe in diesem Repository stammt aus der nativen Windows-Anwendung. Die Layouttests arbeiten zusätzlich mit virtuellen Eingaben. Ein Cross-Check für Linux ersetzt keinen Start auf dem Zielgerät. Eine vollständige Abnahme in Grat, auf Touchgeräten, mit Screenreader und in weiteren Sprachen steht aus.

## Wiederholbare Fachproben

- Der IFC-Fall verwendet einen rechteckigen und einen kreisförmigen Querschnitt mit zwei verketteten Placements. Die Unterkante muss bei 6,4 m liegen. Ein zweiter Fall prüft schräge Körper, deren Hüllboxen einander schneiden, während die Oberflächen noch 30 mm entfernt sind.
- Der Lieferfall erzeugt zwei synthetische IFC-Dateien, speichert die Zuordnung und öffnet sie wieder. Eine veränderte Quelldatei macht den Abgleich ungültig. Der getrennte SQLite-Test prüft das schreibgeschützte Öffnen von PLAN.
- Für einen BCF-Gegencheck die Umgebungsvariable `COORDINATE_PROBE` auf einen freien Pfad wie `test.bcf` setzen. Der Test schreibt K-017. Eine mit einem anderen Werkzeug kommentierte Kopie daneben als `test.reply.bcf` ablegen. Vor einem weiteren Durchlauf einen freien Ausgabepfad mit passendem Antwortnamen wählen. Der Test erwartet genau eine neue Antwort und beim zweiten Lesen keine weitere. Die XML-Datenmodelle aus bcf-client 0.9.0 konnten Thema, Auswahl, Kamera und Bildverweis lesen. Die darin erstellte Antwort wurde als komprimiertes BCF wieder eingelesen.
- Der lokale KI-Test bindet kurzzeitig einen freien Loopback-Port. Eine kontrollierte Antwort ändert erst nach Übernahme die Regel von 50 auf 75 mm. Die tatsächliche Qualität ist vom gewählten Modell abhängig.

## CDE-Austausch lokal prüfen

Für den Integrationstest vor `cargo test --locked` die Umgebungsvariable `COORDINATE_CDE_TEST_EXE` auf die lokale ausführbare Datei von KIONOV.cde setzen. Ohne diese Angabe überspringt der Test den Dienstaufruf. Der Test startet einen eigenen Dienst an 127.0.0.1 mit einer temporären Datenbank. Zwei Konten tauschen synthetische BCF-Revisionen aus. Der Test prüft die einmalige Übernahme des Kommentars und den erneuten Leseversuch nach Rechteentzug. Ein bestehender Projektserver wird dafür nicht benötigt.

## Grenzen des aktuellen Stands

Der Schnitt verwendet vereinfachte Quader. Die Fachmodelle unterstützen analytische Körper, geschlossene Netze aus IFC-Lite und lokale BCF-Dateien. Offene Flächen erlauben keinen Volumennachweis. CDE verwendet persönliche Schlüssel. Ein separater OIDC-Login und die Freigabe sind nicht Teil des Fachwerkzeugs.

Das Programm verwendet keine Telemetrie und benötigt für die lokalen Beispiele keinen Netzzugriff. Aus Quellstand und Nutzertexten können vertrauliche Daten in einem selbst gespeicherten Entwurf entstehen. Nur synthetische Testfälle in dieses Repository aufnehmen. Das betrifft auch Bildschirmfotos und Ausgaben der Kommandozeile.

## Gemeinsame 3D-Ansicht

Die Kamera, Rasterung und Objektauswahl stammen aus [KIONOV.ansicht3d](https://github.com/KION-OV/ansicht3d). Der [Versionsnachweis](../module/ansicht3d.json) gehört zur mitgelieferten [Bibliothek](../module/ansicht3d/). Damit funktioniert der Build ohne benachbarten Checkout. Änderungen am allgemeinen 3D-Kern bitte zentral einreichen. Eine neue geprüfte Version wird mit der Anleitung im Engine-Repository übernommen.

Die fachliche Quelle für Aufträge und Rückgaben ist [KIONOV.plan](https://github.com/KION-OV/KIONOV.plan/blob/main/Plan-Rust/Test/BAU-01/Fachmodule.md). Teste Änderungen mit synthetischen Modellen und prüfe dabei Revision, Objektbezug und Auswahl.
