# Attribution for bundled data

Shown by `symbiot --version --licenses` and in the App's About panel
(`99-integration/release-checklist` behaviour 3).

Each row says whether the data actually ships in this release. Attributing
data that is not present would be as misleading as shipping data with no
attribution — the point of this file is that a user can tell what is on their
machine.

| Source | Used for | License | Ships in this release? |
|---|---|---|---|
| MITRE ATT&CK | tactic and technique names on alerts (`mitre.tactics`, `mitre.techniques`) | [ATT&CK Terms of Use](https://attack.mitre.org/resources/legal-and-branding/terms-of-use/) — free use with attribution | **No.** The bundle generator is not built; alerts carry technique ids and no local names. |
| Natural Earth | the Globe's coastlines and country outlines | public domain | **No.** The Globe renders without a basemap. |
| MaxMind GeoLite2 (GeoIP) | `destination.geo.*` and `destination.as.*` | [GeoLite2 EULA](https://www.maxmind.com/en/geolite2/eula) — attribution required, no redistribution without agreement | **No.** No `.mmdb` ships and none is downloaded; `system.status` reports `geo: unavailable`. |
| Public Suffix List | grouping hostnames by registrable domain | MPL 2.0 | **No.** Domain grouping uses a plain suffix match. |
| Segmentation model (plain-language summaries) | wording of `summary.*` | n/a | **No.** Summaries come from deterministic templates in the rule, never from a model inside the Agent (D-022). |

## Why nothing ships yet

Every entry above is downloaded or generated at install time in the plan, not
vendored into the repository. None of the generators is built, so this release
works without any of them and says so where a user would otherwise be misled:
missing geo data leaves the fields absent rather than blank, and the Globe
shows the destinations without a map behind them.

`packaging/KNOWN-LIMITATIONS.md` repeats the user-visible half of this.

## Symbiot's own dependencies

Code dependencies and their licenses are in `packaging/LICENSES.md`, generated
from the real lockfiles by `tools/dev/licenses.py`.
