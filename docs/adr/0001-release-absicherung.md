# 1. Release und Update-Kette absichern

Stand: 2026-11-28

## Kontext

Die App installiert Updates selbst, sobald `releases/latest/download/latest.json` eine neuere, gültig signierte Version nennt. Wer den privaten Signierschlüssel nutzen kann, erreicht damit alle Installationen. Bisher lag der Schlüssel als Repo-Secret vor, jeder Workflow-Lauf kam also heran. Ein gepushter Tag `v*` veröffentlichte ohne weitere Prüfung sofort ein Release. Tags waren nicht geschützt, und der Release-Build nutzte Caches aus anderen Läufen.

## Alternativen

1. **So lassen:** am einfachsten, aber ein einziger Fehler (falscher Tag, veränderter Workflow, kompromittierter Cache) landet sofort bei allen Nutzern.
2. **Environment mit Freigabe, geschützte Tags, Release als Entwurf, kein Cache im Release-Build:** Nur GitHub-Bordmittel, kein neuer Dienst. Kostet pro Release zwei Klicks und ein paar Minuten Build-Zeit.
3. **Signieren außerhalb von GitHub** (lokal oder mit einem Hardware-Schlüssel): der stärkste Schutz des Schlüssels, aber der Ablauf ist von Hand und hängt an einem Rechner. Für ein Ein-Personen-Projekt im Moment zu aufwendig.

## Entscheidung

Variante 2:

- Die Signier-Secrets liegen nur im Environment `release`. Es ist auf Tags `v*` beschränkt und braucht eine Freigabe durch den Maintainer.
- Eine Tag-Ruleset für `refs/tags/v*`: Nur Admins legen Tags an, verschieben oder löschen ist gesperrt.
- `main` nimmt auch von Admins keine direkten Pushes an (`enforce_admins`).
- Actions müssen per Commit-SHA eingebunden sein.
- Der Release-Build läuft ohne Cache und erzeugt einen Entwurf, veröffentlicht wird von Hand.

## Folgen

- Ein Release braucht drei bewusste Schritte: den Tag pushen, den Build freigeben und den Entwurf veröffentlichen.
- Auch der Commit „Version X.Y.Z“ läuft über einen Pull Request.
- Der Release-Build dauert länger, weil er ohne Cache baut.
- Der Schlüssel bleibt in GitHub. Wird das Konto des Maintainers übernommen, schützt das alles nicht. Dagegen helfen nur 2FA und der Notfallplan in `SECURITY.md`.
