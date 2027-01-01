# smooth-hl: plan and status

A personal fork of [fursonek/smooth](https://github.com/fursonek/smooth) v0.7.1, GPL-3.0-only.
This file was rewritten from a summary of the approved spec; it is not that file word for word.

## Requirements and status

| # | Requirement | Status |
|---|---|---|
| 1 | Own repository, upstream history kept | Done |
| 2 | The updater reads releases of this repository | Code done. Needs the repository public and a release |
| 3 | Calendar colours as in Google Calendar | Config and agenda bar done. Colour values not yet entered |
| 4 | Alt+Space opens Start with its search | Done, not tried on a PC. Not the NTFS file search of Smooth Desktop |
| 5 | Memory cleanup | The memory panel of upstream already ends programs one by one. One button for all is not built |
| 6 | AI usage | Already in upstream: the "AI limits" island |
| 7 | Stock island: price, change, volume | Done, not tried against SSI with a real key |
| 8 | Taskbar left/middle/right, Show desktop | Already in upstream: Settings, Islands |
| 9 | Notice of new upstream versions | Weekly workflow opens an issue |
| 10 | Settings survive a lost or broken file | Fallback added. The cause of the reported loss is not known |
| 11 | Memory no higher than upstream's (66-88 MB measured) | Not measured for this fork |
| 12 | Separate quality check | Not done |

## Stocks

1. Register for SSI FastConnect and make a key that reads market data only.
2. Put the key on the first line of `%LOCALAPPDATA%\Smooth\ssi.key` and the secret on the second. Smooth seals the file for your Windows user when it first reads it.
3. Settings, feeds page, "SSI stocks": type symbols into "Add symbols" and press Enter. Each has a Remove button.

4. Settings, Islands, "SSI stocks": Left, Middle or Right. The bar shows the three that moved most (with 10,000 shares or more), the panel shows up to 30. Prices refresh every minute on weekdays 9:00-15:05 by the clock of the PC.

## Calendar colours

iCalendar feeds are read without colours, so one is chosen per address in `config.toml`:

```toml
[feeds.calendar_colors]
"https://example.com/work.ics" = "#0b8043"
```

A grey price is from an earlier round: the last one brought nothing newer. To reset all settings, delete both `config.toml` and `config.bak.toml`.

## Never commit

Calendar addresses, tokens, API keys and the portfolio stay on the PC.
