# 2. Benachrichtigungen bei gemergten Pull Requests über `pull_request_target`

Stand: 2026-11-28

## Kontext

`notify.yml` soll auch gemergte Pull Requests und Issues an Gotify melden. Dafür braucht der Workflow die Secrets `GOTIFY_URL` und `GOTIFY_TOKEN`. Bei `pull_request` aus Forks stehen Secrets nicht zur Verfügung. `pull_request_target` läuft dagegen immer mit der Workflow-Datei von `main` und mit Secrets, auch wenn der Pull Request aus einem Fork kommt. Titel, Texte und Zweignamen eines Pull Requests oder Issues kann jede Person mit GitHub-Konto frei wählen.

## Alternativen

1. **`pull_request` (closed):** Dieser Auslöser bekommt keine Secrets bei Forks. Wird ein Pull Request aus einem Fork gemergt, bleibt die Nachricht deshalb aus.
2. **`push` auf `main`:** Jeder Merge ist ein Push. Die Nachricht hätte aber nur die Commit-Nachricht, keine PR-Daten wie Nummer, Autor und „gemerged von“.
3. **`pull_request_target` (closed) mit Auflagen:** Dieser Auslöser bekommt vollständige PR-Daten und Secrets in jedem Fall. Er ist aber gefährlich, wenn der Workflow fremden Code auscheckt oder Event-Werte in Skripte einsetzt.

## Entscheidung

Variante 3. Dafür gelten diese Auflagen:

- Kein `actions/checkout`. Der Workflow führt nur Befehle aus seiner eigenen Datei auf `main` aus.
- Keine `${{ github.event.* }}`-Ausdrücke in `run:`. Werte aus dem Event liest nur `jq` aus `$GITHUB_EVENT_PATH`. Diese Werte landen nur in JSON-Strings und werden nicht ausgeführt.
- Auf Workflow-Ebene gilt `permissions: {}`. Der Job hat nur `actions: read`, das braucht er für die Fehlerursache bei `workflow_run`.
- Gemeldet wird nur, wenn `merged == true`. Ein geschlossener, nicht gemergter Pull Request beendet den Job, bevor Secrets gelesen werden.

## Folgen

- Werkzeuge wie zizmor oder actionlint markieren `pull_request_target` grundsätzlich. Bei Änderungen an `notify.yml` müssen die Auflagen oben erneut geprüft werden.
- Änderungen an den Auslösern `issues`, `pull_request_target` und `workflow_run` wirken erst nach dem Merge auf `main`. Vorher lässt sich nur die Probenachricht testen.
- Issue-Nachrichten gibt es nur, wenn der Autor des Issues `OWNER`, `MEMBER` oder `COLLABORATOR` ist (`author_association`, Issue #29). Das gilt für neue und für geschlossene Issues. Sonst könnte jede Person mit GitHub-Konto durch Öffnen und Schließen Nachrichten auslösen. Die Folge: Issues von Fremden, etwa Fehlerberichte, kommen nicht mehr aufs Handy.
