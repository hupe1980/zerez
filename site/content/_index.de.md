+++
title = "zerez"
template = "index.html"

[extra]
eyebrow = "NELEV und ZEREZ · Rust, Python, Kommandozeile"
headline = "Welchen Nachweis braucht diese Anlage?"
headline_accent = "Die Antwort, mit Paragraf."
lede = "Bevor eine Solaranlage, ein Speicher oder ein Windrad ans Netz geht, muss der Betreiber nachweisen, dass die Anlage die technischen Regeln einhält. zerez sagt, welche Dokumente die NELEV verlangt, schlägt Zertifikate im Register ZEREZ nach und erklärt, was ihr Status bedeutet."
start = "Loslegen"
learn = "NELEV und ZEREZ einfach erklärt"
terminal_note = "Echte Antworten. Mit uv können Sie das sofort ausführen. Die Ausgabe ist englisch."
stats_label = "Auf einen Blick"
who_title = "Für wen ist das?"
rule_title = "Ab 135 kW kann 1 kW entscheiden"
rule_text = "Für eine Anlage vom Typ B, ab 135 kW bis unter 36 MW und unter 110 kV, gibt es drei Antworten. Die Grenzwerte gehören zur leichteren Seite."
rule_head = ["Installiert hinter dem Punkt", "Vereinbarte Einspeisung", "Spannung", "Nachweis", "NELEV"]
rule_note = "Eine Einspeisung über 270 kW führt immer in die letzte Zeile."
rule_link = "Kleinere und größere Anlagen und die Bedingungen"
python_title = "In Python fragen"
python_text = "Die Antwort sagt auch, wie viel bis zum einfachen Nachweis fehlt: hier 30 kW Einspeisung."
rust_title = "In Rust fragen"
rust_text = "Dieselben Namen und Antworten, ohne std und ohne Allokation."
why_title = "Sorgfältig, wo es darauf ankommt"
faq_title = "Fragen und Antworten"

[[extra.stats]]
value = "5"
label = "Angaben zum Netzverknüpfungspunkt genügen"

[[extra.stats]]
value = "§"
label = "Paragraf und Satz zu jeder Regel"

[[extra.stats]]
value = "100"
label = "Einheiten mit einer Anfrage nachgeschlagen"

[[extra.stats]]
value = "24 ms"
label = "für die Form von einer Million Nummern auf einem Laptop"

[[extra.who]]
title = "Netzbetreiber"
text = "Alle Zertifikate einer Anmeldung auf einmal prüfen: registriert, heute verwendbar, ersetzt durch welches."

[[extra.who]]
title = "Planer und Installateure"
text = "Vor der Bestellung wissen, ob ein Anlagenzertifikat nötig ist und wie viele Kilowatt darüber entscheiden."

[[extra.who]]
title = "Softwareteams"
text = "Regel und Abfrage in ein Portal, eine Planungssoftware oder ein Energiemanagement einbauen."

[[extra.rules]]
installed = "bis 270 kW"
feed_in = "bis 270 kW"
voltage = "jede"
proof = "Einheiten- und Komponentenzertifikate"
citation = "§ 2 Abs. 4 S. 1"

[[extra.rules]]
installed = "über 270 bis 500 kW"
feed_in = "bis 270 kW"
voltage = "Mittelspannung"
proof = "dieselben und ein Prüfprotokoll für den Entkupplungsschutz"
citation = "§ 2 Abs. 4 S. 2"

[[extra.rules]]
installed = "mehr, oder Niederspannung über 270 kW"
feed_in = "beliebig"
voltage = "Nieder-, Mittelspannung"
proof = "Anlagenzertifikat und Konformitätserklärung"
citation = "§ 2 Abs. 2, 2a"

[[extra.why]]
title = "Jede Regel belegt"
text = "Paragraf und Satz stehen in der Antwort. So kann jeder den Text lesen, auf dem sie beruht."

[[extra.why]]
title = "Genau an der Grenze"
text = "270 kW gehören dazu, 270,000001 kW nicht. Leistungen werden nie gerundet."

[[extra.why]]
title = "Nie aus Versehen verwendbar"
text = "Beim ersten Netzanschluss wird aus einem unbekannten Status, einem fehlenden Datum oder einer Herstellererklärung nie „verwendbar“."

[[extra.why]]
title = "Keine Antwort ist kein Nein"
text = "„Nicht registriert“ und „das Register hat nicht geantwortet“ sind verschiedene Ergebnisse."

[[extra.why]]
title = "Offline, bis Sie fragen"
text = "Nur die Abfrage nutzt das Netzwerk. Regel, Nummern und Status kommen ohne aus."

[[extra.why]]
title = "Mit den Leitfäden abgeglichen"
text = "Rust und Python prüfen dieselben Fälle: beide Seiten jeder Grenze und die Beispiele des VDE FNN."

[[extra.faq]]
q = "Wann braucht eine Anlage kein Anlagenzertifikat?"
a = "Eine Anlage vom Typ B (ab 135 kW) braucht keines, wenn die vereinbarte Einspeisung höchstens 270 kW beträgt und die installierte Leistung hinter dem Netzverknüpfungspunkt höchstens 270 kW, oder ab Mittelspannung höchstens 500 kW mit einem Prüfprotokoll für den Entkupplungsschutz. Einheiten und Komponenten brauchen Zertifikate nach den Regeln für die Niederspannung. Anlagen vom Typ A, unter 135 kW, brauchen keines; ab Mittelspannung kann die EAAV trotzdem einen Entkupplungsschutz verlangen."

[[extra.faq]]
q = "Was braucht eine Anlage in der Mittelspannung außer dem Nachweis?"
a = "Sind 135 bis 500 kW installiert und höchstens 270 kW Einspeisung vereinbart, verlangt § 3 EAAV von jeder Anlage hinter dem Punkt die Frequenzeinstellungen nach den Regeln für die Mittelspannung und eine abgeschaltete Inselnetzerkennung. Über 270 kW kommt ein übergeordneter Entkupplungsschutz dazu. Liegt die Einspeisung unter 54 % der installierten Leistung, muss auch ihre Überwachung den Regeln für die Mittelspannung folgen."

[[extra.faq]]
q = "Was ist die NELEV?"
a = "Die Elektrotechnische-Eigenschaften-Nachweis-Verordnung regelt, wie der Betreiber einer Erzeugungsanlage oder eines Speichers nachweist, dass die technischen Anschlussregeln eingehalten sind. § 2 nennt die nötigen Dokumente. Zuletzt geändert wurde sie im Mai 2024."

[[extra.faq]]
q = "Was ist ZEREZ, und was ist eine ZEREZ-ID?"
a = "ZEREZ ist das öffentliche Zentrale Register für Einheiten- und Komponentenzertifikate, etwa für Wechselrichter, Speicher, Generatoren und Schutzgeräte. Eine ZEREZ-ID ist die Nummer eines Eintrags, zum Beispiel ZE-R018-RV36, mit vier weiteren Ziffern für jede Einheit. Seit dem 1. Februar 2025 müssen Anlagenbetreiber sie dem Netzbetreiber übermitteln."

[[extra.faq]]
q = "Zählt ein Batteriespeicher zu den 270 kW?"
a = "Ja, mit seiner AC-Leistung, außer er sitzt auf der DC-Seite desselben Wechselrichters. Für den Anlagentyp ist ein Speicher eine eigene Anlage, für die installierte Leistung zählt er zur Summe."

[[extra.faq]]
q = "Gilt ein abgelaufenes Zertifikat noch?"
a = "Für eine Anlage, die schon in Betrieb ist, ja: § 5 Abs. 5 Satz 1 NELEV. Für einen ersten Netzanschluss nein: Satz 2. Deshalb fragt zerez immer, wofür das Zertifikat gebraucht wird."

[[extra.faq]]
q = "Wie schlägt zerez ein Zertifikat nach?"
a = "Der Befehl zerez lookup, die Klasse Register in Python und das Feature client in Rust lesen das öffentliche Register hinter zerez.net. Diese Schnittstelle braucht kein Konto, ist aber nicht dokumentiert. Sie kann sich also ändern. Ob und wie Sie sie nutzen dürfen, klären Sie mit dem Betreiber des Registers."

[[extra.faq]]
q = "Ist die Antwort verbindlich?"
a = "Nein. zerez ist keine Rechtsberatung und unabhängig vom Register. Es nennt den Paragrafen, damit Sie ihn lesen können. Es entscheiden die Verordnung, das Register und der Netzbetreiber."
+++
