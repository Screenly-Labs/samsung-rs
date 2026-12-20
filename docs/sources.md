# Sources and command coverage

Samsung does not publish its RS-232 protocols openly. This page lists every source that was used or checked while writing samsung-rs, and which source backs each command the crate implements. Surveyed in December 2026.

**Nothing in this crate has been tested on a Samsung display yet.** Every command is backed by documents and other people's code, and is unit-tested against `MockTransport` frame by frame. The "Verified" column below says how strong that documentary backing is:

- **spec**: in a Samsung specification we read, with the same bytes.
- **spec + impl**: as above, and implemented the same way in independent open-source code.
- **multi-source**: in two or more Samsung documents and open-source implementations that agree.
- **single source**: one document or implementation only.
- **unverified**: sources conflict, or the only source looks wrong.

Status of each source: **read** means we fetched and read it. **seen** means we found only a listing or a snippet. **unreachable** means we could not fetch it. A version or date we could not confirm is "unknown".

## Protocol families

| Family | Displays | Framing | Module |
| --- | --- | --- | --- |
| MDC (Multiple Display Control) | Samsung commercial displays: SyncMaster LFDs (2007 on), and current signage displays (QM, QB, QH, PM, OM, and others) | `AA cmd id len data sum`; reply `AA FF id len A/N cmd data sum`; 9600 8N1 | `samsung_rs::Display` |
| EX-Link | Samsung consumer TVs, 2009–2019 tables (partial coverage of 2006–2008 and 2022) | `08 22 c1 c2 c3 val cs`; reply `03 0C F1` (ACK), `03 0C FF` (NAK), `03 0C F5` + 10 bytes (status, 2011+); 9600 8N1 | `samsung_rs::ExLink` |

Both families share the `Transport` trait and the serial transport. MDC also runs over TCP; EX-Link is serial only.

## MDC sources

| Key | Title | URL | Publisher | Version | Date | License | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M15 | MDC Protocol | <https://vgavro.github.io/samsung-mdc/MDC-Protocol.pdf> | Samsung | 15.0 | 2020-11-06 | none stated (Samsung confidential document hosted by a third party) | read |
| PY | python-samsung-mdc | <https://github.com/vgavro/samsung-mdc> (`samsung_mdc/commands.py`, `connection.py`), commit `073df3b` | Victor Gavro | 1.x, implements M15 | commit 2026-08-19 | BSD-3-Clause (bundled in `data/`) | read (primary reference) |
| M14 | MDC Protocol 2018 (`mdc_ppmxxm6x_protocol_v14.4c`) | <https://github.com/PepperDash/epi-samsung-mdc-display> (`epi-display-simplexample/_config/MDC_Protocol_2018_mdc_ppmxxm6x_protocol_v14.4c.pdf`) | Samsung | 14.4 | 2018-04-04 | none stated | read |
| M13 | MDC Protocol 2015 (`mdc_ppmxxm6x`) | <https://aca.im/driver_docs/Samsung/MDC%20Protocol%202015%20v13.7c.pdf> | Samsung | 13.7c | 2016-02-23 (file name says 2015) | none stated | read |
| M2 | MDC Protocol for SyncMaster 820DX/570DX/400DX(n)/460DX(n)/320DX/46TX(n) | <https://community.cisco.com/> (attachment `63801-Samsung_MDC_RS232_Protocol_Ver-21.pdf`) | Samsung SEC-VD-DSW | 2.0 (file name says 2.1) | 2007-04-17 | none stated | read |
| UMDC | LFD VW Management Solution (MDC application guide) | <https://charmex.net/news/doc/Manual_Oficial_Multiple_Display_Control.pdf> | Samsung | unknown (cites protocol v14.2) | 2018-04 | none stated | read |
| UD | UD46C/UD55C user manual BN46-00332A-06 | <https://physics.umd.edu/hep/drew/wall/BN46-00332A-Eng.pdf> | Samsung | -06 | unknown | none stated | read |
| QBC | QBC series user manual, pp. 48–49 | <https://www.manualslib.com/manual/3385761> | Samsung | unknown | unknown | none stated | read |
| GEN | Samsung Televisions (Generic) v2.7 | Remote Central listing | Samsung | 2.7 | 2008/2009 (per listing) | unknown | seen |
| — | Crestron groups.io thread 35818606; RTI driver page | — | — | — | — | — | unreachable |

Open-source MDC code that was read and compared (licenses as GitHub detects them, December 2026):

| Project | URL | License | Notes |
| --- | --- | --- | --- |
| companion-module-samsung-display, `samsung-lfd` | <https://github.com/bitfocus/companion-module-samsung-display> | MIT | Adds fan `0x44`/`0x8F`, `0x1A:81`, `0x50:00` |
| samsung-mdc-protocol | <https://github.com/magik1969/samsung-mdc-protocol> | none detected by GitHub (npm metadata says MIT) | — |
| epi-samsung-mdc-display | <https://github.com/PepperDash/epi-samsung-mdc-display> | other (GitHub: NOASSERTION) | Adds `0x1B:81` MAC address, `0xD0:78`/`0xD0:84` |
| Protocol-Samsung-MDC (Perl) | <https://github.com/Corion/Protocol-Samsung-MDC> | Artistic-2.0 | Adds `0x96` gamma, `0xC6:81`, `0xCA:A1`, `0xD0:83` |
| SamsungMDCSerial (.NET) | <https://github.com/ibebbs/SamsungMDCSerial> | none | v2.0-era codes; `0x1A` as "red offset" conflicts with M15 |
| Samsung_MDC_Controller | <https://github.com/tinur5/Samsung_MDC_Controller> | MIT | Adds `0xCA:92` |
| @weejewel/samsung-mdc, emdx-controller | <https://github.com/WeeJeWel/samsung-mdc>, <https://github.com/a-elkaim/emdx-controller> | BSD-3-Clause; none detected by GitHub (package metadata says ISC) | E-Paper only, reverse-engineered; reuses `0x25` and `0xC6:81` with meanings that conflict with M15 |
| ha-samsungtv-mdc, homeassistant-samsungmdc | <https://github.com/gethnet/ha-samsungtv-mdc>, <https://github.com/matthijs2704/homeassistant-samsungmdc> | MIT | Home Assistant; both wrap PY, nothing new |
| node-red-contrib-samsung-mdc | <https://github.com/novski/node-red-contrib-samsung-mdc> | none detected by GitHub (package metadata says GPL-3.0) | Nothing new beyond M15 |
| samsung-mdc-rust, `tv-rs-mdc` | <https://github.com/LTBL-Studio/samsung-mdc-rust> | MIT | Rust; nothing new beyond M15 |

No Control4, AMX or Extron driver page with public MDC command detail was found.

## EX-Link sources

| Key | Title | URL | Publisher | Version | Date | License | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| E1 | Samsung Ex-Link RS-232 Control | <https://vgavro.github.io/samsung-mdc/ex-link/Samsung_Ex-Link_RS-232_Control_v1_4.ppt> | Samsung Electronics America | 1.4 | created 2009-05-04, saved 2020-03-16 (file metadata) | none stated | read (slides and embedded 2009–2012 workbooks; images not readable) |
| E2 | Consumer RS232 Control Worksheet | <https://image-us.samsung.com/SamsungUS/samsungbusiness/tv-ci-resources/Samsung-RS232-Control.pdf> | Samsung US | unknown | PDF created 2023-06-27 | none stated | read |
| E3 | `19_tztv_5.5_autoavcontrol_cmd_table_1.9_200130.xlsx` | <https://github.com/NonaSuomy/SamsungTV-RS232-EX-LINK> | Samsung (internal), published by NonaSuomy | 1.9 | 2020-01-30 | none | read (one sheet per year 2009–2019, plus status queries) |
| E4 | Samsung 2011 Televisions (`sam-tv-2011.zip`) | <https://files.remotecentral.com/collection/7305-1/index.html> | Samsung, uploaded by "disker" | unknown | uploaded 2013 | none stated | read (sheets for 2006–2011) |
| E5 | Samsung TV RS232 Codes ("Duct Tape" spreadsheet) | <https://github.com/terickson/tv-api> (`Samsung_Codes.xlsx`) | unknown | unknown | unknown | none | read |
| E6 | Samsung RS232 Codes (Ex-Link), KB 16 | <https://justaddpower.happyfox.com/kb/article/16-samsung-tv-rs-232-commands/> | Just Add Power | — | updated 2023-07-31 | — | read |
| E7 | Samsung RS232 Port Specifications, thread 703453 | <https://www.avsforum.com/threads/samsung-rs232-port-specifications.703453/> (read via the Wayback Machine, 2011-08-27) | AVS Forum users | — | 2006–2011 | — | read (page 1 of 2) |
| E8 | Samsung LCD TV RS232 Protocols, thread 6740 | <https://proforums.harman.com/amx/discussion/6740> (read via the Wayback Machine, 2022-12-06) | AMX forum users | — | 2010–2015 | — | read (attachments not fetched) |
| E9 | Samsung LED TV serial control, thread 91088 | <https://forum.team-mediaportal.com/threads/samsung-ex-link-rs232.91088/> | MediaPortal forum users | — | 2010-12 to 2011-01 | — | read |
| E10 | samsung-exlink, and the Home Assistant "Samsung TV via ExLink" integration | <https://github.com/home-assistant-libs/samsung-exlink>, commit `e2489b3` | home-assistant-libs | 0.0.0 | 2026-10-17 | MIT | read (status query reply format measured on a 2022 Frame) |
| E11 | go-samsung-exlink | <https://github.com/mgoff/go-samsung-exlink> | mgoff | — | 2017-02-08 | MIT | read |
| E12 | exlink | <https://github.com/enlavin/exlink> | enlavin | — | 2015-05-24 | none | read |
| E13 | samsung-tv (npm) | <https://github.com/phillipsnick/samsung-tv> | phillipsnick | 0.3.1 | 2016-11-13 | MIT | read |
| E14 | samsung-tv-serial-console (ESPHome) | <https://github.com/andrewmv/samsung-tv-serial-console> | andrewmv | — | 2026-05-27 | none | read |
| E15 | tv-api | <https://github.com/terickson/tv-api> | terickson | — | 2021-12-30 | none | read |
| — | Samsung EX-Link Control Kodi add-on | <https://github.com/jknight2014/Samsung-EXLink-Control-Kodi-Addon> | jknight2014 | — | 2016-01-05 | none | read (power toggle only) |
| — | BrightSign community post on Samsung UD46E-A serial commands | linked from PY's `ex-link/README.md` | — | — | — | — | unreachable (not found) |
| — | Crutchfield owner's manuals HLR5078, 30550A650, 30561A750 (RS-232 pages) | linked from E7 | Samsung | — | — | — | seen |
| — | SamyGO wiki, "Ex-Link Cable for C/D/E Series" | <https://wiki.samygo.tv> | — | — | — | — | seen |

## MDC command coverage

"Specs" lists the versions whose command index contains the code: M2 (v2.0, 2007), M13 (v13.7c, 2016), M14 (v14.4, 2018), M15 (v15.0, 2020). Every command below is also implemented in PY.

| Code | Command | Method(s) | Specs | Verified |
| --- | --- | --- | --- | --- |
| `00` | Status | `status` | M2 M13 M14 M15 | spec + impl |
| `0B` | Serial number | `serial_number` | M2 M13 M14 M15 | spec + impl |
| `0D` | Error status | `error_status` | M2 M13 M14 M15 | spec + impl |
| `0E` | Software version | `software_version` | M2 M13 M14 M15 | spec + impl |
| `10` | Model number | `model_number` | M2 M13 M14 M15 | spec + impl |
| `11` | Power | `power`, `set_power` | M2 M13 M14 M15 | spec + impl |
| `12` | Volume | `volume`, `set_volume` | M2 M13 M14 M15 | spec + impl |
| `13` | Mute | `mute`, `set_mute` | M2 M13 M14 M15 | spec + impl |
| `14` | Input source | `input_source`, `set_input_source` | M2 M13 M14 M15 | spec + impl (M2 has fewer sources) |
| `15` | Picture size | `picture_aspect`, `set_picture_aspect` | M2 M13 M14 M15 | spec + impl (M2's values are a subset) |
| `19` | Screen size | `screen_size` | M13 M14 M15 | spec + impl |
| `1B:82` | Network configuration | `network_configuration`, `set_network_configuration` | M14 M15 | spec + impl |
| `1B:85` | Network mode | `network_mode`, `set_network_mode` | M14 M15 | spec + impl |
| `1D` | MDC connection | `mdc_connection`, `set_mdc_connection` | M13 M14 M15 | spec + impl |
| `24`–`28` | Contrast, brightness, sharpness, colour, tint | `contrast` … `set_tint` | M2 M13 M14 M15 | spec + impl |
| `33` | Auto power | `auto_power`, `set_auto_power` | M13 M14 M15 | spec + impl |
| `36` | Remote control (IR) | `remote_control_enabled`, `set_remote_control_enabled` | M2 M13 M14 M15 | spec + impl |
| `3E` | Colour tone | `color_tone`, `set_color_tone` | M2 M13 M14 M15 | spec + impl |
| `3F` | Colour temperature | `color_temperature`, `set_color_temperature` | M2 M13 M14 M15 | spec + impl (M2 uses a 0–10 scale) |
| `4A` | Standby | `standby`, `set_standby` | M13 M14 M15 | spec + impl |
| `58` | Manual lamp (backlight) | `backlight`, `set_backlight` | M2 M13 M14 M15 | spec + impl |
| `5D` | Safety lock | `safety_lock`, `set_safety_lock` | M2 M13 M14 M15 | spec + impl |
| `5F` | Panel lock | `panel_lock`, `set_panel_lock` | M2 M13 M14 M15 | spec + impl (M14 calls it "Key Lock (MFM)") |
| `62` | Volume up/down | `step_volume` | M13 M14 M15 | spec + impl |
| `67` | Device name | `device_name` | M13 M14 M15 | spec + impl |
| `70` | OSD | `osd_enabled`, `set_osd_enabled` | M2 M13 M14 M15 | spec + impl |
| `71` | Picture mode | `picture_mode`, `set_picture_mode` | M2 M13 M14 M15 | spec + impl |
| `72` | Sound mode | `sound_mode`, `set_sound_mode` | M2 M13 M14 M15 | spec + impl |
| `77` | All keys lock | `all_keys_lock`, `set_all_keys_lock` | M2 M13 M14 M15 | spec + impl |
| `83` | Panel on time | `panel_on_time` | M2 M13 M14 M15 | spec + impl (any reply length up to 8 bytes accepted, as PY does) |
| `8A` | Model name | `model_name` | M2 M13 M14 M15 | spec + impl |
| `92` | Energy saving | `energy_saving`, `set_energy_saving` | M13 M14 M15 | spec + impl |
| `9F` | Reset | `reset` | M13 M14 M15 | spec + impl |
| `B0` | Virtual remote | `press_key` | M13 M14 M15 | spec + impl |
| `B5` | Network standby | `network_standby`, `set_network_standby` | M13 M14 M15 | spec + impl |
| `B9` | Display ID on screen | `show_display_id` | M13 M14 M15 | spec + impl (moved from `C5` in rev 11.5) |
| `C5` | Clock (seconds) | `clock`, `set_clock` | M13 M14 M15 | spec + impl |
| `F9` | Panel on/off | `panel_on`, `set_panel_on` | M13 M14 M15 | spec + impl |
| any | Any other M15 command | `get`, `set` | M15 | raw bytes, no parsing |

Legacy codes from M2 only, exposed as constants in `commands::legacy` for `get`/`set`, with no typed methods:

| Code | Command | Source | Verified |
| --- | --- | --- | --- |
| `01`, `02`, `03` | Time, on time, off time (12-hour) | M2; SamsungMDCSerial | single source (M14 rev 12.8 marks them unsupported) |
| `05` | Audio (treble/bass/balance reply) | M2; SamsungMDCSerial | single source |
| `16` | Direct channel (later `17`) | M2 | single source |
| `29`–`2B` | Red, green, blue gain | M2; SamsungMDCSerial | single source |
| `2C`–`2E` | Treble, bass, balance | M2; SamsungMDCSerial | single source |
| `41` | Main/PIP swap | M2; SamsungMDCSerial | single source |
| `4F` | Video wall | M2 | single source (M14 marks it unsupported) |
| `7A`, `7E`, `7F` | Signal balance, gain, sharpness | M2 | single source |
| `85` | Temperature limit | M2 (0–125), M14 (75–124) | spec; the two ranges differ |

Protocol behaviour by spec version:

| Behaviour | M2 (2007) | M13–M15 | In the crate |
| --- | --- | --- | --- |
| Display ID range | 0–99, with ID 0 sent as `0xFF` | 0–253 (M15 rev 14.9c) | any byte; `commands::legacy::ID_ZERO` for M2 |
| Broadcast (`0xFE`) | executed, never acknowledged | examples use `0xFE` | `send_without_reply`; replies from any ID accepted |
| Serial | 9600 8N1, under 4 m, DB-9 pins 2/3/5 | same; 3.5 mm jack on newer models | `SerialTransport` |
| TCP | — | port 1515, optional TLS with PIN (`MDCSTART<<TLS>>`, then `MDCAUTH<<PASS>>` or `MDCAUTH<<FAIL:xxxx>>`; from PY, not in M15) | `TcpTransport`; `tcp://[PIN@]host[:port]` |

Typed in the `settings`, `schedule` and `signage` modules, all from M15 and cross-checked with PY where PY has the command:

| Module | Codes |
| --- | --- |
| `settings` (one byte each) | `18`, `1A:81`–`82`, `1C:83`, `1F`, `21:01`, `21:03`–`06`, `21:08`–`0A`, `21:50`–`56`, `2F`–`32`, `34`, `37`, `38`, `3C`, `3D`, `40`, `42`–`45`, `47`, `48`, `51`–`56`, `59`, `5A`, `5C`, `61`, `65`, `68`, `73`, `75`, `76`, `78`, `79`, `84`–`87`, `8C:81`, `8F`, `90`, `94`–`96`, `9C`–`9E`, `AF`, `B1`, `B3`, `B8`, `C6:81`–`82`, `C7:81`, `C8:81`–`85`, `C9:81`–`85`, `CA:60`–`63`, `CA:70`, `CA:81`, `CA:83`–`85`, `CA:91`–`93`, `CA:A1`, `CA:B0`, `E4`, `FE:51`, `FE:62`, `FE:81`, `FE:91`, `FE:A1`, `FE:B1`, `FE:C1`, `FE:D1` (white balance) |
| `schedule` | timers `A4`–`A6`, `AB`–`AE` (15- and 13-byte layouts), clock without seconds `A7`, holidays `A8`/`A9`, DST `B6`, weekly restart `1B:A2`, auto lamp `57` |
| `signage` | video `04`, RGB `06`, sound `09` (5- and 7-band replies), Auto Motion Plus `0F`, pixel shift `4C`, sensors `50:00`–`03`, ticker `63`, video wall model `89`, ambient brightness `A1`, OSD types `A3`, auto source `CA:82`, Wi-Fi network `1B:8A`, `MagicInfo` channel and server `1C:81`/`82`, launcher URL `C7:82`, content download `C7:53` |

Left raw on purpose, because the layout depends on the model year or the spec describes it only partly: PIP status `07`, maintenance `08`, direct channel `17`, `1B:A4`, `21:02`/`07`/`0B`/`0C`, `4B`, `5B` (safety screen variants), `8B`, `B2`, `B7`, `CA:64`–`66`, `CA:71`, the LED wall `D0` family, `D2`, `E0`, `FD`, the E-Paper commands, and codes named only in M14's revision history. All but the E-Paper ones can be sent raw with `get`/`set`.

## EX-Link command coverage

Bytes are `c1 c2 c3 value`; the crate adds the header and checksum.

| Command | Bytes | API | Sources that agree | Verified | Notes |
| --- | --- | --- | --- | --- | --- |
| Power toggle | `00 00 00 00` | `commands::POWER_TOGGLE` | E1 E2 E3 E4 E5 E10 E13, Kodi add-on | multi-source | — |
| Power off | `00 00 00 01` | `power_off` | E1–E7, E9–E15 | multi-source | — |
| Power on | `00 00 00 02` | `power_on` | E1–E7, E10, E12–E14 | multi-source | E9, E11 and E15's "old" mode send checksum `D6` (the toggle's); the correct one is `D4`. E7 and E8 report that power-on from standby fails on some sets. |
| Volume set | `01 00 00 vv` | `set_volume` | E1–E5, E12, E13, E15 | multi-source | — |
| Volume up / down | `01 00 01 00` / `01 00 02 00` | `commands::VOLUME_UP` / `VOLUME_DOWN` | E1–E7, E9, E11–E15 | multi-source | E10 uses key codes instead |
| Mute toggle | `02 00 00 00` | `commands::MUTE_TOGGLE`, `set_mute` | all | multi-source | `set_mute` queries first (2011+) |
| Channel up / down | `03 00 01 00` / `03 00 02 00` | `commands::CHANNEL_UP` / `CHANNEL_DOWN` | E1 E3 E4 (2009–11) E5 E12 E13 E15 | multi-source | E4's 2008 sheet has channel down `03 00 02 01` |
| Direct channel | `04 c2 c3 vv` | `set_channel`, `channel_command` | E1 (example), E3 (encoding) | spec | 14-bit channel, or 10-bit major + 10-bit minor with the top bit of `c2` set |
| Input TV | `0A 00 00 00` | `set_input(ExLinkInput::Tv)` | E1–E5, E9, E10, E12, E13, E15 | multi-source | The 2006 sheet numbers inputs differently; not supported |
| AV 1–3 | `0A 00 01 0n` | `ExLinkInput::Av` | E1–E5, E9, E10, E12, E13 | multi-source | — |
| S-Video 1–3 | `0A 00 02 0n` | `ExLinkInput::SVideo` | E1–E5, E9, E10 | multi-source | — |
| Component 1–3 | `0A 00 03 0n` | `ExLinkInput::Component` | E1–E5, E9, E10 | multi-source | — |
| PC 1–3 | `0A 00 04 0n` | `ExLinkInput::Pc` | E1–E5, E9, E10 | multi-source | — |
| HDMI 1–4 | `0A 00 05 0n` | `ExLinkInput::Hdmi` | E1–E6, E9, E10, E11, E14 | multi-source | E3's 2012 sheet marks HDMI 4 unsupported |
| DVI 1–3 | `0A 00 06 0n` | `ExLinkInput::Dvi` | E1–E5, E10 | multi-source | — |
| Picture size | `0B 0A 01 vv` | `commands::PICTURE_SIZE` | E1–E6, E10 | multi-source | E13 sends `0B 0B 01` (wrong). 2008 adds Wide values `06`–`08`; 2006 uses `0B 01 00 vv`. |
| Key press | `0D 00 00 kk` | `press_key`, `press_key_code` | E1 E2 E3 E5 E6 E8 E10 E14 | multi-source | Named keys are those E2, E3, E5 and E10 agree on |
| Status query | `F0 cc 00 00` | `query`, `power`, `volume` | E3 (2011+), E10 | spec + impl | E1 says older sets have no status. E10 measured the reply as ACK, then `03 0C F5` and 10 bytes. |

Key codes named in `ExLinkKey`, agreed by E2, E3, E5 and E10: SOURCE `01`, POWER `02`, SLEEP `03`, digits `04`–`06`/`08`–`0A`/`0C`–`0E`/`11`, VOL+ `07`, VOL− `0B`, MUTE `0F`, CH− `10`, CH+ `12`, PRE-CH `13`, GREEN `14`, YELLOW `15`, BLUE `16`, MENU `1A`, TV `1B`, INFO `1F`, MINUS `23`, CAPTION `25`, EXIT `2D`, STOP `46`, PLAY `47`, REC `49`, PAUSE `4A`, TOOLS `4B`, GUIDE `4F`, RETURN `58`, SUBTITLE `59`, UP `60`, DOWN `61`, RIGHT `62`, LEFT `65`, CH LIST `6B`, RED `6C`, HOME `76`, SMART HUB `79`, HDMI `8B`.

These are unverified and left unnamed (send them with `press_key_code` or `ExLink::send`):

- ENTER: `2E` in E2 and E3 (2019), `68` in E1, E5, E6 and E14 (older sets).
- `7D`, `98`, `A8`, `A9`: the sources give them different meanings.
- Streaming-app keys: E3 and E5 disagree.
- E8's experimentally guessed labels.

Known but not implemented as typed commands, because the bytes change between model years:

- Picture settings (`0B …`): the contrast and tint codes moved in 2006/2008, and the ranges changed in 2017.
- Picture mode: the 2006 values differ.
- Sound mode (`0C 00 00 vv`): E2, E3's 2019 sheet and E10 are off by one compared with the 2009–2018 sheets.
- Sound settings: shifted by one in 2008.
- OSD (`0E …`): the polarity reversed in 2017.
- 3D: moved in 2016.
- Ambient and Art Mode.
- The 2006 layout and the 2007 single-character protocol (E4 only).

All of these can be sent with `ExLink::send`. Negative values (Shadow Detail, white balance) have no documented encoding.

## Coverage by spec revision and model year

Which of the archived documents list each command the crate defines. These tables were generated from the text of each source: the command index of M13, M14 and M15, the command list in section 2 of M2, and the per-year sheets of E3 (2009–2019) and E4 (2006 and 2008). A model accepts a command only if its own firmware does, so a mark here means "documented for that generation", not "works on every model of that year".

### MDC

The revisions stand for successive generations of Samsung's commercial displays: M2 for the 2007 `SyncMaster` DX/TX LFDs, M13 for the 2015 lineup (file name `mdc_ppmxxm6x`), M14 for 2018, and M15 for 2020 and later. Nothing was found for the years in between, so treat a command as available from the first revision that lists it.

Legend: ✓ listed. · only the parent command is listed (the subcommand is newer). ≠ the code exists with a different meaning or range (see the M2 legacy table above). Blank: not listed. Module `raw` means no typed method; send it with `get`/`set`.

| Code | Command | Module | M2 | M13 | M14 | M15 |
| --- | --- | --- | --- | --- | --- | --- |
| `00` | Power, volume, mute, input and picture size in one reply | `display` | ✓ | ✓ | ✓ | ✓ |
| `04` | Video settings in one reply (contrast .. colour temperature) | `signage` | ✓ | ✓ | ✓ | ✓ |
| `06` | PC (RGB) settings in one reply | `signage` | ✓ | ✓ | ✓ | ✓ |
| `09` | Sound settings in one reply (volume, balance, equaliser, SRS) | `signage` |  | ✓ | ✓ | ✓ |
| `0B` | Serial number | `display` | ✓ | ✓ | ✓ | ✓ |
| `0D` | Lamp, temperature, sensor, signal and fan health | `display` | ✓ | ✓ | ✓ | ✓ |
| `0E` | Firmware version | `display` | ✓ | ✓ | ✓ | ✓ |
| `0F` | Auto Motion Plus (mode, blur and judder reduction) | `signage` |  | ✓ | ✓ | ✓ |
| `10` | Panel kind and model code | `display` | ✓ | ✓ | ✓ | ✓ |
| `11` | Power state | `display` | ✓ | ✓ | ✓ | ✓ |
| `12` | Volume 0-100 | `display` | ✓ | ✓ | ✓ | ✓ |
| `13` | Audio mute | `display` | ✓ | ✓ | ✓ | ✓ |
| `14` | Input source | `display` | ✓ | ✓ | ✓ | ✓ |
| `15` | Picture size | `display` | ✓ | ✓ | ✓ | ✓ |
| `18` | Screen mode | `settings` |  | ✓ | ✓ | ✓ |
| `19` | Screen diagonal in inches | `display` |  | ✓ | ✓ | ✓ |
| `1A:81` | Outdoor mode | `settings` |  |  |  | ✓ |
| `1A:82` | Internal heat-exchanger fan speed 0-100 | `settings` |  |  |  | ✓ |
| `1B:82` | Wired IP configuration | `display` |  |  | ✓ | ✓ |
| `1B:85` | DHCP or static addressing | `display` |  |  | · | ✓ |
| `1B:8A` | Add a Wi-Fi network (SSID and password) | `signage` |  |  | · | ✓ |
| `1B:A2` | Weekly restart (weekdays and time) | `schedule` |  |  | · | ✓ |
| `1C:81` | `MagicInfo` channel number | `signage` |  |  | · | · |
| `1C:82` | `MagicInfo` server URL | `signage` |  |  | ✓ | ✓ |
| `1C:83` | `MagicInfo` content orientation | `settings` |  |  | ✓ | ✓ |
| `1D` | Whether MDC listens on RS-232C or RJ45 | `display` |  | ✓ | ✓ | ✓ |
| `1F` | Still (freeze) picture | `settings` |  |  | ✓ | ✓ |
| `21:01` | LED picture size | `settings` |  |  | ✓ | ✓ |
| `21:03` | HDR inverse tone mapping | `settings` |  |  | ✓ | ✓ |
| `21:04` | HDR dynamic peaking | `settings` |  |  | ✓ | ✓ |
| `21:05` | HDR colour mapping | `settings` |  |  | ✓ | ✓ |
| `21:06` | Picture size "fit to screen" (picture control) | `settings` |  |  | ✓ | ✓ |
| `21:08` | FHD/UHD output | `settings` |  |  | ✓ | ✓ |
| `21:09` | Live mode | `settings` |  |  | ✓ | ✓ |
| `21:0A` | HDR dynamic range extension | `settings` |  |  | · | ✓ |
| `21:50` | Colour enhancement | `settings` |  |  | ✓ | ✓ |
| `21:51` | Dynamic backlight | `settings` |  |  | ✓ | ✓ |
| `21:52` | Fit to screen | `settings` |  |  | ✓ | ✓ |
| `21:53` | Uniformity correction | `settings` |  |  | · | ✓ |
| `21:54` | Gamma mode (HDR transfer function) | `settings` |  |  | · | ✓ |
| `21:55` | Black equaliser | `settings` |  |  | · | ✓ |
| `21:56` | HDR+ | `settings` |  |  | · | ✓ |
| `24` | Contrast 0-100 | `display` | ✓ | ✓ | ✓ | ✓ |
| `25` | Brightness 0-100 | `display` | ✓ | ✓ | ✓ | ✓ |
| `26` | Sharpness 0-100 | `display` | ✓ | ✓ | ✓ | ✓ |
| `27` | Colour 0-100 | `display` | ✓ | ✓ | ✓ | ✓ |
| `28` | Tint 0-100 (red; green is 100 minus it), in steps of 2 | `display` | ✓ | ✓ | ✓ | ✓ |
| `2F` | Coarse adjustment step (PC source) | `settings` | ✓ | ✓ | ✓ | ✓ |
| `30` | Fine adjustment step (PC source) | `settings` | ✓ | ✓ | ✓ | ✓ |
| `31` | Move the picture horizontally (PC source) | `settings` | ✓ | ✓ | ✓ | ✓ |
| `32` | Move the picture vertically (PC source) | `settings` | ✓ | ✓ | ✓ | ✓ |
| `33` | Power on automatically when mains power returns | `display` |  | ✓ | ✓ | ✓ |
| `34` | Close the on-screen menu | `settings` | ✓ | ✓ | ✓ | ✓ |
| `36` | Remote control (IR) receiver enabled | `display` | ✓ | ✓ | ✓ | ✓ |
| `37` | RGB contrast 0-100 | `settings` | ✓ | ✓ | ✓ | ✓ |
| `38` | RGB brightness 0-100 | `settings` | ✓ | ✓ | ✓ | ✓ |
| `3C` | Picture-in-picture on/off | `settings` | ✓ | ✓ | ✓ | ✓ |
| `3D` | Run auto adjustment (PC source) | `settings` | ✓ | ✓ | ✓ | ✓ |
| `3E` | Colour tone | `display` | ✓ | ✓ | ✓ | ✓ |
| `3F` | Colour temperature in hundreds of kelvin | `display` | ✓ | ✓ | ✓ | ✓ |
| `40` | PIP source | `settings` | ✓ | ✓ | ✓ | ✓ |
| `42` | PIP size | `settings` | ✓ | ✓ | ✓ | ✓ |
| `43` | PIP position | `settings` | ✓ | ✓ | ✓ | ✓ |
| `44` | Fan speed 0-100 | `settings` |  | ✓ | ✓ | ✓ |
| `45` | User auto colour (reset or run) | `settings` |  | ✓ | ✓ | ✓ |
| `47` | Sound source: main or PIP (older code; see `SOUND_SELECT`) | `settings` | ✓ | ✓ | ✓ | ✓ |
| `48` | Auto volume | `settings` |  | ✓ | ✓ | ✓ |
| `4A` | Standby mode | `display` |  | ✓ | ✓ | ✓ |
| `4C` | Pixel shift (screen burn protection) | `signage` |  | ✓ | ✓ | ✓ |
| `50:00` | Light sensor reading (lux) | `signage` |  |  |  | ✓ |
| `50:01` | Heat-exchanger temperature | `signage` |  |  |  | ✓ |
| `50:02` | LED plate temperature | `signage` |  |  |  | ✓ |
| `50:03` | Final duty (0-1023) | `signage` |  |  |  | ✓ |
| `51` | Equaliser 100 Hz, 0-20 | `settings` |  | ✓ | ✓ | ✓ |
| `52` | Equaliser 300 Hz, 0-20 | `settings` |  | ✓ | ✓ | ✓ |
| `53` | Equaliser 1 kHz, 0-20 | `settings` |  | ✓ | ✓ | ✓ |
| `54` | Equaliser 3 kHz, 0-20 | `settings` |  | ✓ | ✓ | ✓ |
| `55` | Equaliser 10 kHz, 0-20 | `settings` |  | ✓ | ✓ | ✓ |
| `56` | Energy saving on/off (LFD) | `settings` |  |  | ✓ | ✓ |
| `57` | Auto lamp (backlight schedule) | `schedule` | ✓ | ✓ | ✓ | ✓ |
| `58` | Backlight level 0-100 ("manual lamp") | `display` | ✓ | ✓ | ✓ | ✓ |
| `59` | Run a safety screen now | `settings` |  | ✓ | ✓ | ✓ |
| `5A` | Inverse picture | `settings` |  | ✓ | ✓ | ✓ |
| `5C` | Video wall mode (natural or full) | `settings` | ✓ | ✓ | ✓ | ✓ |
| `5D` | Safety lock | `display` | ✓ | ✓ | ✓ | ✓ |
| `5F` | Front panel key lock | `display` | ✓ | ✓ | ✓ | ✓ |
| `61` | Channel up/down | `settings` |  | ✓ | ✓ | ✓ |
| `62` | Volume one step up or down | `display` |  | ✓ | ✓ | ✓ |
| `63` | Ticker (scrolling message) | `signage` |  | ✓ | ✓ | ✓ |
| `65` | Sound source: main or PIP | `settings` |  | ✓ | ✓ | ✓ |
| `67` | Network device name | `display` |  | ✓ | ✓ | ✓ |
| `68` | Internal or external speaker | `settings` |  | ✓ | ✓ | ✓ |
| `70` | On-screen display enabled | `display` | ✓ | ✓ | ✓ | ✓ |
| `71` | Picture mode | `display` | ✓ | ✓ | ✓ | ✓ |
| `72` | Sound mode | `display` | ✓ | ✓ | ✓ | ✓ |
| `73` | Digital noise reduction | `settings` | ✓ | ✓ | ✓ | ✓ |
| `75` | PC colour tone | `settings` | ✓ | ✓ | ✓ | ✓ |
| `76` | Auto adjustment on source change | `settings` | ✓ | ✓ | ✓ | ✓ |
| `77` | Remote control and panel keys locked together | `display` | ✓ | ✓ | ✓ | ✓ |
| `78` | SRS `TruSurround` XT | `settings` | ✓ | ✓ | ✓ | ✓ |
| `79` | Film mode | `settings` | ✓ | ✓ | ✓ | ✓ |
| `83` | Total panel-on time in 10-minute units | `display` | ✓ | ✓ | ✓ | ✓ |
| `84` | Video wall on/off | `settings` | ✓ | ✓ | ✓ | ✓ |
| `85` | Temperature limit 75-124 °C | `settings` | ≠ | ✓ | ✓ | ✓ |
| `86` | Brightness sensor on/off | `settings` | ✓ | ✓ | ✓ | ✓ |
| `87` | Dynamic contrast | `settings` |  | ✓ | ✓ | ✓ |
| `89` | Video wall layout and position | `signage` | ✓ | ✓ | ✓ | ✓ |
| `8A` | Model name | `display` | ✓ | ✓ | ✓ | ✓ |
| `8C:81` | Video wall frame alignment | `settings` |  |  | ✓ | ✓ |
| `8F` | Fan control mode | `settings` |  | ✓ | ✓ | ✓ |
| `90` | Game mode | `settings` |  |  |  | ✓ |
| `92` | Energy saving level | `display` |  | ✓ | ✓ | ✓ |
| `94` | HDMI black level | `settings` |  | ✓ | ✓ | ✓ |
| `95` | Black adjust | `settings` |  | ✓ | ✓ | ✓ |
| `96` | Gamma | `settings` |  | ✓ | ✓ | ✓ |
| `9C` | Edge enhancement | `settings` |  | ✓ | ✓ | ✓ |
| `9D` | Colour space | `settings` |  | ✓ | ✓ | ✓ |
| `9E` | xvYCC | `settings` |  | ✓ | ✓ | ✓ |
| `9F` | Reset settings | `display` |  | ✓ | ✓ | ✓ |
| `A1` | Ambient brightness mode and lamp value | `signage` |  | ✓ | ✓ | ✓ |
| `A3` | On-screen message types | `signage` |  | ✓ | ✓ | ✓ |
| `A4–A6, AB–AE` | On/off timers 1-3 (`0xA4`-`0xA6`) and 4-7 (`0xAB`-`0xAE`) | `schedule` |  | ✓ | ✓ | ✓ |
| `A7` | Clock with minutes (models up to 2013) | `schedule` |  | ✓ | ✓ | ✓ |
| `A8` | Add or delete holidays | `schedule` |  | ✓ | ✓ | ✓ |
| `A9` | Read holidays | `schedule` |  | ✓ | ✓ | ✓ |
| `AF` | Input name (device type label) of the current source | `settings` |  | ✓ | ✓ | ✓ |
| `B0` | Press a remote control key | `display` |  | ✓ | ✓ | ✓ |
| `B1` | `DisplayPort` daisy chain mode | `settings` |  | ✓ | ✓ | ✓ |
| `B3` | Video conference sound mode | `settings` |  | ✓ | ✓ | ✓ |
| `B5` | Keep the network up in standby | `display` |  | ✓ | ✓ | ✓ |
| `B6` | Daylight saving time | `schedule` |  | ✓ | ✓ | ✓ |
| `B8` | Start or end Auto ID setting | `settings` |  | ✓ | ✓ | ✓ |
| `B9` | Show the display ID on screen | `display` |  | ✓ | ✓ | ✓ |
| `C5` | Clock with seconds (models from 2013 on) | `display` |  | ✓ | ✓ | ✓ |
| `C6:81` | Auto power off after 4 hours without input | `settings` |  | · | ✓ | ✓ |
| `C6:82` | Brightness limit | `settings` |  | · | ✓ | ✓ |
| `C7:53` | Content download URL (signage players, e-paper) | `signage` |  | · | · | · |
| `C7:81` | Launcher: play via `MagicInfo`, URL Launcher or `MagicIWB` | `settings` |  | · | ✓ | ✓ |
| `C7:82` | URL Launcher address | `signage` |  | · | ✓ | ✓ |
| `C8:81` | Menu orientation | `settings` |  | · | ✓ | ✓ |
| `C8:82` | Source content orientation | `settings` |  | · | ✓ | ✓ |
| `C8:83` | Aspect ratio when rotated | `settings` |  | · | ✓ | ✓ |
| `C8:84` | PIP orientation | `settings` |  | · | ✓ | ✓ |
| `C8:85` | Menu size | `settings` |  | · | ✓ | ✓ |
| `C9:81` | HDMI sound source | `settings` |  |  | ✓ | ✓ |
| `C9:82` | Equaliser 200 Hz, 0-20 | `settings` |  |  | ✓ | ✓ |
| `C9:83` | Equaliser 500 Hz, 0-20 | `settings` |  |  | ✓ | ✓ |
| `C9:84` | Equaliser 2 kHz, 0-20 | `settings` |  |  | ✓ | ✓ |
| `C9:85` | Equaliser 5 kHz, 0-20 | `settings` |  |  | ✓ | ✓ |
| `CA:60` | SBOX indoor/outdoor mode | `settings` |  | · | · | ✓ |
| `CA:61` | Dimming mode | `settings` |  | · | · | ✓ |
| `CA:62` | Constant brightness at night | `settings` |  | · | · | ✓ |
| `CA:63` | Brightness change period 10-70 minutes | `settings` |  | · | · | ✓ |
| `CA:70` | HDMI-CEC | `settings` |  | · | · | ✓ |
| `CA:81` | Auto source switching on/off | `settings` |  | · | ✓ | ✓ |
| `CA:82` | Auto source switching sources | `signage` |  | · | ✓ | ✓ |
| `CA:83` | Power-on delay in seconds | `settings` |  | · | · | ✓ |
| `CA:84` | Power on the PC module with the display | `settings` |  | · | · | ✓ |
| `CA:85` | Power off the PC module with the display | `settings` |  | · | · | ✓ |
| `CA:91` | What the power button does | `settings` |  | · | ✓ | ✓ |
| `CA:92` | Touch control admin lock | `settings` |  | · | ✓ | ✓ |
| `CA:93` | DICOM picture mode | `settings` |  | · | · | ✓ |
| `CA:A1` | Power off after 15 minutes without signal | `settings` |  | · | ✓ | ✓ |
| `CA:B0` | Minimum backlight for the eco sensor | `settings` |  | · | ✓ | ✓ |
| `E4` | Apply video wall settings to the current source or `MagicInfo` | `settings` |  | ✓ | ✓ | ✓ |
| `F9` | Panel (backlight and picture) on or off, leaving the display powered. Note the inverted wire values: `0x00` is on, `0x01` off | `display` |  | ✓ | ✓ | ✓ |
| `FE:51` | Screen mute. Not documented even in v15.0; from python-samsung-mdc | `settings` |  |  | · | · |
| `FE:62` | White balance mode | `settings` |  |  | · | ✓ |
| `FE:81` | White balance red gain | `settings` |  |  | ✓ | ✓ |
| `FE:91` | White balance green gain | `settings` |  |  | ✓ | ✓ |
| `FE:A1` | White balance blue gain | `settings` |  |  | ✓ | ✓ |
| `FE:B1` | White balance red offset | `settings` |  |  | ✓ | ✓ |
| `FE:C1` | White balance green offset | `settings` |  |  | ✓ | ✓ |
| `FE:D1` | White balance blue offset | `settings` |  |  | ✓ | ✓ |

Totals (✓): M2 52, M13 104, M14 146, M15 171 of 174. The three rows without a ✓ under M15 come from python-samsung-mdc: `1C:81`, `C7:53` and `FE:51` are under parent codes that M15 documents, but M15 omits the subcommands themselves.

### EX-Link

From the 2009–2019 sheets of E3 (one per model year) and E4's 2006 and 2008 sheets. 2007 sets use a single-character protocol (E4) that the crate does not speak.

| Command | Bytes | API | 2006 | 2008 | 2009 | 2010 | 2011 | 2012 | 2013 | 2014 | 2015 | 2016 | 2017 | 2018 | 2019 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Power toggle | `00 00 00 00` | `commands::POWER_TOGGLE` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Power off | `00 00 00 01` | `power_off` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Power on | `00 00 00 02` | `power_on` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Volume set | `01 00 00 v` | `set_volume` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Volume up | `01 00 01 00` | `commands::VOLUME_UP` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Volume down | `01 00 02 00` | `commands::VOLUME_DOWN` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Mute toggle | `02 00 00 00` | `set_mute` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Channel up | `03 00 01 00` | `commands::CHANNEL_UP` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Channel down | `03 00 02 00` | `commands::CHANNEL_DOWN` |  |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Direct channel | `04 …` | `set_channel` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Input TV | `0a 00 00 00` | `ExLinkInput::Tv` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| AV 1–3 | `0a 00 01 00` | `ExLinkInput::Av` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| S-Video 1–3 | `0a 00 02 00` | `ExLinkInput::SVideo` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Component 1–3 | `0a 00 03 00` | `ExLinkInput::Component` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| PC 1–3 | `0a 00 04 00` | `ExLinkInput::Pc` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| HDMI 1–3 | `0a 00 05 00` | `ExLinkInput::Hdmi` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| HDMI 4 | `0a 00 05 03` | `ExLinkInput::Hdmi(4)` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| DVI 1–3 | `0a 00 06 00` | `ExLinkInput::Dvi` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Picture size 16:9 | `0b 0a 01 00` | `commands::PICTURE_SIZE` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Picture size 4:3 | `0b 0a 01 04` | `commands::PICTURE_SIZE` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Picture size Zoom 1/2, Wide Fit, Screen Fit | `0b 0a 01 01` | `commands::PICTURE_SIZE` |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |  |  |
| Key press | `0d 00 00 v` | `press_key` |  |  |  |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |  | ✓ | ✓ |
| Query power | `f0 00 00 00` | `power` |  |  |  |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Query volume | `f0 01 00 00` | `volume` |  |  |  |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Query mute | `f0 02 00 00` | `query(query::MUTE)` |  |  |  |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Query channel | `f0 03 00 00` | `query(query::CHANNEL)` |  |  |  |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Query source | `f0 04 00 00` | `query(query::SOURCE)` |  |  |  |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Query picture size | `f0 05 00 00` | `query(query::PICTURE_SIZE)` |  |  |  |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |  |
| Query picture mode | `f0 07 00 00` | `query(query::PICTURE_MODE)` |  |  |  |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Query sound mode | `f0 08 00 00` | `query(query::SOUND_MODE)` |  |  |  |  | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |

Notes:

- 2006 numbers inputs and picture sizes differently (`0A 00 00 0n`, `0B 01 00 vv`). Only the commands marked in the 2006 column carry over.
- 2008 sends channel down as `03 00 02 01`; send it with `ExLink::send`. Its picture sizes match 2009, plus Wide values `06`–`08`.
- E3 has no key-press row in its 2009, 2010 and 2017 sheets. The other sources listed under "Key press" above use `0D` without tying it to model years.
- Status queries (`F0`) start in 2011. The 2019 sheet has no picture-size query, and the 2018 and 2019 sheets drop Zoom, Wide Fit and Screen Fit.
- No per-year table after 2019 was found. E10 measured the status-query reply on a 2022 Frame, and E2 (2023) still documents EX-Link for current sets.

## Serial and wiring notes

- **MDC:** 9600 baud, 8N1, no flow control, cable under 4 m (M2, M13, M14, M15). M2 labels the DB-9 pins TxD 2, RxD 3, GND 5; M13 and later label them RxD 2, TxD 3, GND 5. These are probably the two ends of the same cable. The UD46C manual calls for a crossed, shielded cable up to 15 m. Set the display's MDC connection (`1D`) to RS-232C.
- **EX-Link:** 9600 baud, 8N1, no flow control (E4, E5, E7, E9–E13; E1 gives only the baud rate). The 3.5 mm jack is wired tip = TV RxD (DB-9 pin 2), ring = TV TxD (pin 3), sleeve = GND (pin 5) per E2, E7 and E10; some adapters swap tip and ring. Samsung's cable is AA39-00311A (E1). The jack must be in UART mode in the service menu; "Debug" mode runs at 115200 and ignores commands (E9). Sets without a native jack (Q60 and the 8000 series, per E2) need Samsung's USB-to-EX-Link dongle and "EXT Link Support" and "USB Serial" turned on in the service menu.

## Could not verify

- No command has been run against a real display.
- AVS Forum thread page 2 and its attachments; the AMX thread attachments; the Crutchfield manuals; the BrightSign post.
- Images inside E1 (pinout and serial-settings screenshots).
- MDC spec versions other than 2.0, 13.7c, 14.4 and 15.0.
- Whether codes named only in M14's revision history have full sections in M15.
