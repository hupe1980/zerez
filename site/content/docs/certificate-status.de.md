+++
title = "Status eines Zertifikats"
description = "Gültig, erweitert, zurückgezogen, ersetzt, abgelaufen, ungültig: was jeder Status für den ersten Netzanschluss und für Anlagen in Betrieb bedeutet."
slug = "zertifikat-status"
weight = 50
updated = 2026-12-28
[extra]
h1 = "Was bedeutet der Status eines ZEREZ-Zertifikats?"
seo = "Abgelaufen oder ungültig? Status von ZEREZ-Zertifikaten"
+++

Ein abgelaufenes Zertifikat deckt eine Anlage in Betrieb weiter ab, taugt aber nicht mehr für einen
ersten Netzanschluss. Ein ungültiges taugt für beides nicht. Deshalb fragt zerez, wofür das Zertifikat
gebraucht wird und an welchem Tag.

| Im Register steht | Erster Netzanschluss | Anlage in Betrieb |
|---|---|---|
| gültig | verwendbar, innerhalb der Laufzeit | verwendbar, ab dem ersten Tag |
| gültig (erweitert durch …) | verwendbar, innerhalb der Laufzeit | verwendbar, ab dem ersten Tag |
| abgelaufen | nicht verwendbar, § 5 Abs. 5 S. 2 | verwendbar, ab dem ersten Tag, § 5 Abs. 5 S. 1 |
| zurückgezogen, zurückgezogen (nicht ersetzt) | nicht verwendbar | ein Mensch entscheidet |
| ersetzt, zurückgezogen (ersetzt durch …) | nicht verwendbar | ein Mensch entscheidet |
| ungültig | nicht verwendbar, § 5 Abs. 4 | nicht verwendbar, § 6 Abs. 2 S. 1 Nr. 2 |
| etwas anderes | unbekannt | unbekannt |

[Die Abfrage](@/docs/register.de.md) holt Status und Daten aus dem Register. zerez liest auch dessen
englische Texte wie „Valid / Ongoing“, „Void“ und „Expired / Invalid“. Der letzte heißt auf Deutsch
„abgelaufen“, also nicht „ungültig“.

```python
from datetime import date
from zerez import Certificate, kind_from_register, status_from_register

certificate = Certificate(
    kind=kind_from_register("Zertifikat"),
    status=status_from_register("gültig"),
    valid_from=date(2024, 1, 1),
    valid_until=date(2026, 12, 31),
)
answer = certificate.usable_for("first_connection", date(2027, 1, 1))

print(answer.verdict, answer.reason, answer.citation)
# not_usable expired NELEV § 5(5) s. 2
```

## Zertifikate ohne letzten Tag

Zertifikate nach VDE-AR-N 4105, den Regeln für die Niederspannung, haben ein Ausstellungsdatum und
**keinen letzten Tag**. Genau sie braucht der einfache Nachweis, der Fall ist also häufig. Schreiben Sie
dafür `"no_end"` (in Rust `ValidUntil::NoEnd`):

```python
from datetime import date
from zerez import Certificate

certificate = Certificate(
    kind="certificate",
    status="valid",
    valid_from=date(2024, 5, 17),
    valid_until="no_end",
)
print(certificate.usable_for("first_connection", date(2026, 12, 28)))
# usable: the certificate is valid
```

`None` heißt, dass Sie den letzten Tag nicht kennen. Dann entscheidet ein Mensch.

Ist ein solches Zertifikat „abgelaufen“, hat der Hersteller es so gekennzeichnet, meist weil es für
dieselbe Einheit ein neueres gibt. Der Grund heißt dann `marked_expired`: Suchen Sie das neuere. § 5
Abs. 5 spricht vom Ablauf eines Zeitraums, deshalb nennt zerez ihn hier nicht.

## Die Einzelheiten

- **Status und Daten zählen beide.** Ein erster Netzanschluss braucht einen passenden Status und einen
  Tag innerhalb der Laufzeit. Der erste und der letzte Tag gehören dazu.
- **Ein unbekanntes Datum** heißt beim ersten Netzanschluss: Ein Mensch entscheidet. Steht in Ihren
  Daten `1900-01-01`, fehlt das Datum.
- **Nur ein Zertifikat ist eines.** Im Register stehen auch Herstellererklärungen und
  Prototypenbestätigungen; das Feld heißt „Art des Nachweisdokuments“. Bei ihnen entscheidet ein
  Mensch, oder sie sind nicht verwendbar, wenn das Register sie als ungültig führt.
- **In Betrieb** heißt, dass die Anlage noch die Eigenschaften hat, die das Zertifikat beschreibt. Nach
  einer wesentlichen Änderung kann es seine Gültigkeit verlieren (§ 5 Abs. 1). Vor dem ersten Tag des
  Zertifikats entscheidet ein Mensch (`not_yet_valid`): Die Anlage muss mit einem anderen
  angeschlossen worden sein.
- **Erneute Inbetriebnahme** am selben Netzverknüpfungspunkt, oder an einem neuen, den der
  Netzbetreiber zugewiesen hat, zählt als in Betrieb, wenn die Eigenschaften noch dieselben sind (§
  5 Abs. 5 S. 3). Ein Umzug an einen anderen Punkt ist ein erster Netzanschluss.
- **Zurückgezogen, in Betrieb:** Der Eintrag im Register sollte sagen, ob das Zertifikat für
  bestehende Anlagen weiter gilt. Nur eine falsche Konformitätsaussage wirkt zurück.
- **„Verifiziert“** und Ähnliches ist kein Status. Es heißt, dass Hersteller und Zertifizierer den
  Eintrag geprüft haben, nicht dass das Zertifikat gültig ist.
- **„Erweitert“** heißt, dass ein zweites Zertifikat dieses ergänzt. Prüfen Sie, welches Ihre Einheit
  beschreibt.
- **Kein Paragraf** in der Antwort heißt, dass sie auf der Erklärung des Registers zu seinen Status
  beruht oder darauf, dass etwas fehlt, nicht auf einem Satz der NELEV. „Zurückgezogen“ kennt die
  Verordnung nicht. Bei „verwendbar“ verlassen Sie sich auf das, was im Register steht: [§ 4 Abs.
  8](#keep-what-you-read).

## Bewahren Sie auf, was Sie gelesen haben {#keep-what-you-read}

Wer das Register nutzt, darf sich nach NELEV § 4 Abs. 8 auf seinen Inhalt verlassen, solange er es nicht
besser weiß oder wissen müsste. Ist die Antwort später noch wichtig, speichern Sie Nummer, Status, Daten
und den Zeitpunkt, zu dem Sie gelesen haben. Die Abfrage liefert ihn als `read_at`.
