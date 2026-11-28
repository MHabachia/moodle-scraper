# Changelog

## Unveröffentlicht

- Sicherheit: Fehlermeldungen und das Protokoll schwärzen jetzt auch Session-Cookies (`MoodleSession…`, `MOODLEID…`), Sesskeys und Tokens in JSON, URL-kodierte Sesskeys und Tokens sowie `access_token`. Fehler beim Lesen einer Antwort werden wie Netzwerkfehler geschwärzt weitergegeben. Eine konkrete Lücke war nicht bekannt.

## 1.3.6

- Sicherheit: Abhängigkeiten mit bekannten Schwachstellen aktualisiert: `rustls-webpki` 0.103.17 und `webpki-roots` 1.0.12 (Prüfung von TLS-Zertifikaten), `url` 2.5.9 und `cookie` 0.18.3.
- Sicherheit: Links mit Zugangsdaten in der Adresse (`user:pw@`) werden nicht mehr abgerufen.
- Sicherheit: Unverschlüsseltes http ist nur noch für `localhost` und Loopback-Adressen erlaubt, nicht mehr für beliebige `*.localhost`-Namen.
- Build: Die CI prüft jetzt wirklich, ob die erzeugten TypeScript-Typen zum Rust-Code passen. Die Einstellung dafür griff bisher nicht, wenn `cargo` aus dem Wurzelordner lief.
- Build: Ein Release wird erst nach Freigabe gebaut, ohne Cache und als Entwurf, der von Hand veröffentlicht wird. Der Signierschlüssel liegt nur noch im geschützten Release-Environment.

## 1.3.5

- Sicherheit: Bei einer https-Instanz folgt die App keiner Weiterleitung auf http mehr, auch nicht auf denselben Host. Vorher konnte das Session-Cookie so unverschlüsselt gesendet werden. Das Cookie ist jetzt als `Secure` markiert, und Weiterleitungen auf Adressen mit Zugangsdaten in der URL werden abgelehnt.

## 1.3.4

- Update-Pakete werden ab dieser Version mit dem neuen, passwortgeschützten Schlüssel signiert. Wer noch eine Version vor 1.3.3 hat, installiert diese Version einmal von Hand.

## 1.3.3

- Sicherheit: Der Schutz vor Weiterleitungen in interne Netze erkennt jetzt auch IPv4-Adressen, die als IPv6 geschrieben sind (`::ffff:127.0.0.1`), und prüft beim Auflösen von Namen, ob sie auf interne Adressen zeigen. Der Moodle-Host selbst bleibt davon ausgenommen.
- Sicherheit: Anfragen an Moodles Schnittstelle folgen keinen Weiterleitungen mehr.
- Die Größenbegrenzung für Dateien gilt jetzt auch, wenn der Server keine Dateigröße mitschickt.
- Der Update-Schlüssel wird gewechselt (neuer Schlüssel mit Passwort). Diese Version enthält den neuen öffentlichen Schlüssel und ist noch mit dem alten signiert, damit bestehende Installationen automatisch aktualisieren können.
- Interne Verbesserungen am Build: klarere Job-Namen, Zeitgrenzen und eine Sperre gegen gleichzeitige Releases.

## 1.3.2

- Behoben: Bei langen Kurs- und Ordnernamen landeten die Dateien eines Moodle-Ordners in mehreren unterschiedlich gekürzten Ordnern („Übung Fr. Dr“, „Übung Fr. Dr. K“ und so weiter). Alle Dateien eines Ordners kommen jetzt in denselben Ordner.
- Unter macOS werden Namen nicht mehr unnötig gekürzt, die Pfadgrenze von Windows gilt dort nicht. Bereits geladene Ordner mit gekürzten Namen bleiben bestehen und können gelöscht werden; die App lädt die Dateien beim nächsten Mal in die vollständigen Ordner.
- Abhängigkeiten aktualisiert (`zip` 9.0.5, Updater-Plugin 2.14.1), damit bekannte Sicherheitshinweise zu `zip` erledigt sind.

## 1.3.1

- Der Windows-Installer und die Deinstallation zeigen jetzt das App-Icon statt des Standard-Icons des Installers.
- Externe Links sind auf die Projektseite beschränkt; die App kann keine beliebigen Adressen mehr öffnen.
- Installationshinweis für macOS ohne Terminal-Befehl (Freigabe unter „Datenschutz & Sicherheit“).
- Kleine Abhängigkeits-Updates und zusätzliche Tests.

## 1.3.0

- Automatische Updates: Die App sucht beim Start nach einer neuen Version (in den Einstellungen abschaltbar), zeigt einen Hinweis und installiert nach Bestätigung. Im Info-Dialog lässt sich manuell suchen. Während eines Downloads ist das Installieren gesperrt.
- Die Update-Pakete sind signiert. Die Release-Dateien umfassen deshalb zusätzlich `latest.json` und ein macOS-Update-Paket.
- Wer noch 1.2.0 oder älter nutzt, installiert 1.3.0 einmal von Hand.

## 1.2.0

- Neue Info-Seite („Über die App“) mit Zweck, Technik, Version und Link zum Quellcode, erreichbar über das Info-Symbol in der oberen Leiste.

## 1.1.1

- Fristen: Die Abfrage an Moodle fragte zu viele Einträge auf einmal an und scheiterte mit „Limit must be between 1 and 50“. Sie ist jetzt auf 50 begrenzt.

## 1.1.0

Erste öffentliche Version.

- Anmeldung im normalen Moodle-Fenster (auch Uni-SSO und Zwei-Faktor), optional angemeldet bleiben über den Passwortspeicher des Systems (macOS: Schlüsselbund, Windows: Anmeldeinformationsverwaltung).
- Kursliste mit Suche, Filtern und Mehrfachauswahl.
- Download von Dateien, Ordnern, Aufgaben-Anhängen und Links als Ordner oder ZIP je Kurs.
- Vorschau vor dem Download, Delta-Sync, parallele Downloads mit Wiederholungen.
- Neu anmelden und weitermachen, wenn die Sitzung während des Downloads abläuft.
- Fristen aus dem Moodle-Kalender, Export als `.ics`.
- Tray-Betrieb und automatischer Sync (optional).
- Deutsch und Englisch, helles und dunkles Design.
