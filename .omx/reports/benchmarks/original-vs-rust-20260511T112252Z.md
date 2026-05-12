# original scc vs scc-rust benchmark (20260511T112252Z)

- original: `scc` — scc version 3.7.0
- rust: `/home/samuraj/Documents/code/scc/scc-rust/target/release/scc` — scc version 3.7.0

| case | original median | rust median | rust/orig | original totals | rust totals |
| --- | ---: | ---: | ---: | --- | --- |
| languages-list | 0.0041s | 0.0016s | 0.38x | languages=358 | languages=364 |
| examples-language-json | 0.0194s | 0.0281s | 1.45x | langs=140, files=142, lines=67758, code=19208, comments=37585, blank=10965 | langs=147, files=150, lines=67925, code=19262, comments=37680, blank=10983 |
| examples-json | 0.0235s | 0.0628s | 2.67x | langs=155, files=226, lines=74535, code=23785, comments=38689, blank=12061 | langs=163, files=238, lines=74706, code=23835, comments=38791, blank=12080 |
| linux-c-h-json | 1.1115s | 17.2608s | 15.53x | langs=2, files=63328, lines=36695077, code=27675192, comments=4473910, blank=4545975 | langs=2, files=63220, lines=36602020, code=27606365, comments=4463977, blank=4531678 |
| linux-c-h-no-complexity-json | 0.8555s | 3.9466s | 4.61x | langs=2, files=63328, lines=36695077, code=27675192, comments=4473910, blank=4545975 | langs=2, files=63220, lines=36602020, code=27606365, comments=4463977, blank=4531678 |
| linux-full-json-single-run | 1.2102s | 22.6855s | 18.74x | langs=51, files=88112, lines=42006064, code=31997374, comments=4739024, blank=5269666 | langs=54, files=88541, lines=41917447, code=31925607, comments=4732902, blank=5258938 |
