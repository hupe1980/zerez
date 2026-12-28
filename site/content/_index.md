+++
title = "zerez"
template = "index.html"

[extra]
eyebrow = "NELEV and ZEREZ · Rust, Python, command line"
headline = "Which proof does this plant need?"
headline_accent = "Answered, with the paragraph."
lede = "Before a solar plant, a battery or a wind turbine is connected to the German grid, its operator has to prove that it meets the technical rules. zerez says which documents the regulation NELEV asks for, looks certificates up in the ZEREZ register, and tells what their status means."
start = "Get started"
learn = "NELEV and ZEREZ explained"
terminal_note = "Real answers. With uv installed, you can run this now."
stats_label = "At a glance"
who_title = "Who is it for?"
rule_title = "From 135 kW, 1 kW can decide"
rule_text = "A type B plant, from 135 kW to below 36 MW and below 110 kV, gets one of three answers. The limits belong to the easier side."
rule_head = ["Installed behind the point", "Agreed feed-in", "Voltage", "Proof", "NELEV"]
rule_note = "Feed-in over 270 kW always leads to the last row."
rule_link = "Smaller and larger plants, and the conditions"
python_title = "Ask in Python"
python_text = "The answer also says how far the plant is from the simpler proof: here 30 kW of feed-in."
rust_title = "Ask in Rust"
rust_text = "The same names and answers, without std and without allocation."
why_title = "Careful where it matters"
faq_title = "Questions"

[[extra.stats]]
value = "5"
label = "facts about a connection point are enough"

[[extra.stats]]
value = "§"
label = "paragraph and sentence with every rule"

[[extra.stats]]
value = "100"
label = "units looked up in one request"

[[extra.stats]]
value = "24 ms"
label = "to check the form of a million numbers on a laptop"

[[extra.who]]
title = "Grid operators"
text = "Check every certificate of a connection request at once: registered, usable today, replaced by which one."

[[extra.who]]
title = "Planners and installers"
text = "Know before you order whether the plant needs a plant certificate, and how many kilowatts decide it."

[[extra.who]]
title = "Software teams"
text = "Build the rule and the lookup into a portal, a planning tool or an energy management system."

[[extra.rules]]
installed = "up to 270 kW"
feed_in = "up to 270 kW"
voltage = "any"
proof = "Unit and component certificates"
citation = "§ 2(4) s. 1"

[[extra.rules]]
installed = "over 270 to 500 kW"
feed_in = "up to 270 kW"
voltage = "medium"
proof = "The same, and a test record of the decoupling protection"
citation = "§ 2(4) s. 2"

[[extra.rules]]
installed = "more, or low voltage over 270 kW"
feed_in = "any"
voltage = "low, medium"
proof = "Plant certificate and declaration of conformity"
citation = "§ 2(2), (2a)"

[[extra.why]]
title = "Every rule cited"
text = "Paragraph and sentence come with the answer, so anyone can read the text it rests on."

[[extra.why]]
title = "Exact at the limit"
text = "270 kW is inside, 270.000001 kW is not. Power is never rounded."

[[extra.why]]
title = "Never usable by accident"
text = "For a first connection, an unknown status, a missing date or a manufacturer's declaration never becomes \"usable\"."

[[extra.why]]
title = "No answer is not a no"
text = "\"Not registered\" and \"the register did not answer\" are different results."

[[extra.why]]
title = "Offline until you ask"
text = "Only the lookup uses the network. The rule, the numbers and the statuses work without it."

[[extra.why]]
title = "Checked against the guides"
text = "Rust and Python run the same cases: both sides of every limit, and the worked examples of VDE FNN."

[[extra.faq]]
q = "When does a plant need no plant certificate (Anlagenzertifikat)?"
a = "A type B plant (from 135 kW) needs none if the agreed feed-in is at most 270 kW and the installed power behind the connection point is at most 270 kW, or at most 500 kW from medium voltage upwards with a test record of the decoupling protection. Its units and components need certificates under the low-voltage rules. Type A plants, below 135 kW, need none; from medium voltage upwards they may still need a decoupling protection under the EAAV."

[[extra.faq]]
q = "What does a plant at medium voltage need besides the proof?"
a = "If 135 to 500 kW are installed and the agreed feed-in is at most 270 kW, EAAV § 3 asks every plant behind the point for the frequency settings of the medium-voltage rules, with island detection off. Above 270 kW installed it adds a decoupling protection for the whole point. If the feed-in is below 54 % of the installed power, its monitoring has to follow the medium-voltage rules."

[[extra.faq]]
q = "What is NELEV?"
a = "The Elektrotechnische-Eigenschaften-Nachweis-Verordnung is the German regulation on how the operator of a generating plant or storage proves that it meets the technical connection rules. Its § 2 says which documents are needed. It was last changed in May 2024."

[[extra.faq]]
q = "What is ZEREZ, and what is a ZEREZ ID?"
a = "ZEREZ is the public German register of unit and component certificates, for inverters, storage, generators and protection devices. A ZEREZ ID is the number of an entry, such as ZE-R018-RV36, with four more digits for each unit. Since 1 February 2025 plant operators have to give it to the grid operator."

[[extra.faq]]
q = "Does a battery count towards the 270 kW?"
a = "Yes, with its AC power, unless it is on the DC side of the same inverter. A battery is a plant of its own when the plant type is decided, and part of the total when the installed power is."

[[extra.faq]]
q = "Is an expired certificate still good?"
a = "For a plant already in operation, yes: NELEV § 5(5) sentence 1. For a first connection, no: sentence 2. That is why zerez always asks what the certificate is to be used for."

[[extra.faq]]
q = "How does zerez look a certificate up?"
a = "The command zerez lookup, the class Register in Python and the feature client in Rust read the public register behind zerez.net. That interface needs no account but is not documented, so it can change. Whether and how you may use it is yours to settle with the operator of the register."

[[extra.faq]]
q = "Is the answer binding?"
a = "No. zerez is not legal advice and is independent of the register. It names the paragraph so that you can read it; the regulation, the register and the grid operator decide."
+++
