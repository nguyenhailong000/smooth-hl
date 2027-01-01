# smooth-hl: plan and status

A personal fork of [fursonek/smooth](https://github.com/fursonek/smooth) v0.7.1, GPL-3.0-only.
This file was rewritten from a summary of the approved spec; it is not that file word for word.

## Requirements and status

| # | Requirement | Status |
|---|---|---|
| 1 | Own repository, upstream history kept | Done |
| 2 | The updater reads releases of this repository | Code done. A private repository answers 404 to it |
| 3 | Calendar colours as in Google Calendar | Config and agenda bar done. Colour values not yet entered |
| 4 | Alt+Space launcher, as in Smooth Desktop | Not started |
| 5 | Memory cleanup, as in Smooth Desktop | Not started. It closes background processes without a window, so it needs a confirmation step |
| 6 | AI usage | Not started |
| 7 | Stock ticker: price and intraday volume of the portfolio | Not started. Source: SSI FastConnect API, needs the owner's key |
| 8 | Take in new upstream versions | By hand: `git fetch upstream && git merge upstream/main` |
| 9 | Memory no higher than upstream's (66-88 MB measured) | Not measured for this fork |
| 10 | Separate quality check: privacy, speed, parity | After the features |

## Calendar colours

iCalendar feeds are read without colours, so one is chosen per address in `config.toml`:

```toml
[feeds.calendar_colors]
"https://example.com/work.ics" = "#0b8043"
```

## Never commit

Calendar addresses, tokens, API keys and the portfolio stay on the PC.
