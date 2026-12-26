<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="">

<h1>Limpid Lint</h1>

Findet schwer lesbaren Rust-Code und macht zu jeder Stelle einen kurzen Vorschlag. Es ergänzt Clippy, ohne es zu wiederholen.

[Website (Englisch)](https://limpid-lint.nafru.com/en/) | [Download](https://github.com/0furkancolak/limpid-lint/releases/latest) | [Sponsern](https://github.com/sponsors/nafrucom)

[English](README.md) | [Türkçe](README.tr.md) | Deutsch

[![Version](https://img.shields.io/github/v/release/0furkancolak/limpid-lint)](https://github.com/0furkancolak/limpid-lint/releases/latest)
[![CI](https://github.com/0furkancolak/limpid-lint/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/limpid-lint/actions/workflows/ci.yml)
[![Lizenz](https://img.shields.io/badge/Lizenz-Apache--2.0-blue)](LICENSE)

</div>

![Limpid Lint meldet ein namenloses Tupelfeld, ein nacktes true-Argument und eine Kette aus neun Methodenaufrufen, jeweils mit Codezeile und Vorschlag](docs/ekran.png)

## Warum

Der Code lässt sich kompilieren, und Clippy schweigt. Trotzdem weiß niemand beim Lesen von `render(page, true, 3)`, was `true` bedeutet, ohne die Funktion zu öffnen. Was ist `row.2`? Was geschieht in der Mitte einer Kette aus acht Aufrufen? In jedem Review stehen dieselben Kommentare, weil die üblichen Werkzeuge nicht auf solche Stellen achten.

Limpid Lint sucht genau diese Muster und sagt, was dort stattdessen stehen könnte. So bleibt beim Review Zeit für die Logik.

## Funktionen

Diese Regeln laufen immer. Ein Fund wird gemeldet, sobald die Zahl die Grenze überschreitet, und die Grenzen können Sie ändern:

| Regel | Was sie findet | Grenze |
| --- | --- | --- |
| `positional-bool` | Nackte Argumente `true` und `false`, etwa `render(page, true)` | 0 |
| `magic-index` | Unerklärte Zahlen wie `row.2`, `fields[4]` und `&bytes[4..8]` | 0 |
| `large-test-module` | Große `#[cfg(test)]`-Module mitten im Code | 50 Zeilen |
| `long-method-chain` | Lange Ketten von Methodenaufrufen | 6 Aufrufe |
| `long-closure-chain` | Lange Ketten von Aufrufen mit Closures | 3 Aufrufe |
| `unused-allow` | Ausnahmekommentare ohne Wirkung | 0 |

- **Sechs weitere Regeln auf Wunsch.** Lange `match`-Zweige und Bedingungen, verneinte und sehr kurze Namen, große Tupel als Rückgabetyp und auskommentierter Code.
- **Nur Ihre Änderungen.** `--changed` prüft vorgemerkte Dateien, `--since origin/main` die Dateien Ihres Branches.
- **Ruhiger Einstieg in älteren Projekten.** Eine Baseline blendet die heutigen Funde aus, gemeldet werden nur neue.
- **Einstellungen je Pfad.** `limpid-lint.toml` legt Grenzen, `warn` oder `error`, ausgeschlossene Dateien und Ausnahmen für einzelne Ordner fest.
- **Jede Regel erklärt sich selbst.** `--explain` nennt den Grund, ein Beispiel und die Einstellungen.
- **Ausgabe für die CI.** JSON, SARIF und Anmerkungen für GitHub Actions.

## Installation

**macOS und Linux** mit [Homebrew](https://brew.sh):

```sh
brew install 0furkancolak/tap/limpid-lint
```

**Windows** mit [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install limpid-lint
```

**Installationsprogramme und Archive** finden Sie auf [der Seite der neuesten Version](https://github.com/0furkancolak/limpid-lint/releases/latest):

| System | Datei |
| --- | --- |
| Windows (x86_64) | `-setup.exe`, installiert nur für Ihr Benutzerkonto und trägt das Programm in `PATH` ein, oder `.zip` |
| Debian und Ubuntu (x86_64) | `.deb` |
| Andere Linux-Systeme (x86_64) | `.tar.gz` |
| macOS (Apple Silicon und Intel) | `.zip` |

Das Mac-Paket ist signiert und von Apple beglaubigt. Die Windows-Dateien sind nicht signiert, deshalb warnt Windows, wenn Sie eine von Hand heruntergeladene Datei öffnen. Ob ein Download unbeschädigt ist, können Sie mit der Datei `SHA256SUMS` auf derselben Seite prüfen. Die Git-Optionen brauchen `git`.

**Aus dem Quellcode** mit einer stabilen Rust-Version:

```sh
git clone https://github.com/0furkancolak/limpid-lint
cd limpid-lint
cargo install --locked --path .
```

## Schnellstart

```sh
limpid-lint                            # das aktuelle Verzeichnis prüfen
limpid-lint --changed                  # nur die in Git vorgemerkten Dateien prüfen
limpid-lint --since origin/main        # die auf Ihrem Branch geänderten Dateien prüfen
limpid-lint --explain magic-index      # warum es eine Regel gibt, mit Beispiel
limpid-lint init                       # eine limpid-lint.toml mit allen Regeln und Einstellungen anlegen
```

Der Exit-Code ist 0 bei sauberem Code oder reinen Warnungen, 1 bei Funden und 2, wenn etwas nicht geprüft werden konnte.

Ein Kommentar nimmt eine einzelne Stelle aus:

```rust
draw(3, true); // limpid-lint: allow(positional-bool)
```

In einem bestehenden Projekt halten Sie die heutigen Funde einmal fest und prüfen danach gegen diese Liste:

```sh
limpid-lint --write-baseline limpid-baseline.json
limpid-lint --baseline limpid-baseline.json
```

## Grenzen

- **Geprüft wird nur die Syntax, Typen sind unbekannt.** Ausnahmen richten sich nach Namen. Einzelne Funde sind deshalb falsch, und manche Probleme bleiben unentdeckt.
- Makrodefinitionen und Makros mit eigener Syntax werden nicht geprüft.
- `--fix` schreibt Ihren Code nicht um. Es entfernt nur Ausnahmekommentare ohne Wirkung.
- `--watch` prüft nach jeder Änderung wieder alle Dateien.
- Die SARIF-Ausgabe wurde gegen das offizielle Schema geprüft, aber nie zu GitHub hochgeladen. Die Anmerkungen wurden nicht in einem echten Actions-Lauf ausprobiert.
- Dateinamen werden Byte für Byte verglichen. Unter macOS spielt das bei Namen mit Umlauten oder Akzenten eine Rolle.
- **Unter Windows hat es noch niemand von Hand benutzt.** Die Tests laufen dort auf einem Rechner von GitHub mit Windows Server 2022. Der Intel-Teil des Mac-Pakets lief mit Rosetta, nicht auf einem echten Intel-Mac.

Was jede Regel auslässt, steht in der [vollständigen Liste](docs/usage.md#limits). Die Referenz enthält auch den [Vergleich mit Clippy](docs/usage.md#comparison-with-clippy).

## Dokumentation

- [Referenz auf Englisch](docs/usage.md): alle Regeln und Einstellungen, Ausgabeformate, Ausnahmen, der Vergleich mit Clippy, die Funktionsweise und sämtliche Grenzen. Eine deutsche Fassung gibt es nicht.
- [Änderungen](CHANGELOG.md) (Englisch)
- [Sicherheit](SECURITY.md) (Englisch)

## Mitmachen

Fehler und Ideen können Sie als [Issue](https://github.com/0furkancolak/limpid-lint/issues) melden. Bevor Sie eine Änderung einreichen, sollten `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` und `cargo test --locked` fehlerfrei durchlaufen. Sicherheitslücken gehören nicht in ein öffentliches Issue. Wie Sie sie vertraulich melden, steht in [SECURITY.md](SECURITY.md).

## Unterstützen

Limpid Lint ist kostenlos. Wenn Ihnen das Programm hilft, können Sie die Arbeit über [GitHub Sponsors](https://github.com/sponsors/nafrucom) unterstützen. Alle Funktionen bleiben in jedem Fall kostenlos.

## Lizenz

[Apache-2.0](LICENSE). Die Lizenzen der enthaltenen Bibliotheken stehen in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).

Entwickelt von [Nafru](https://nafru.com). Für alles andere gibt es die [Kontaktseite](https://nafru.com/de/kontakt).
