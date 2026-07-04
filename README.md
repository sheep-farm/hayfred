# hayfred

A native [Hayashi](https://github.com/sheep-farm/hayashi) plugin for fetching data from the [FRED API](https://fred.stlouisfed.org/docs/api/fred/) (Federal Reserve Economic Data, St. Louis Fed).

## Install

```bash
hay install sheep-farm/hayfred
```

## Requirements

A free FRED API key is required. Get one at [https://fred.stlouisfed.org/docs/api/api_key.html](https://fred.stlouisfed.org/docs/api/api_key.html).

## Usage

```hay
import("hayfred")

let gdp = hayfred::fred("GDP", api_key="YOUR_API_KEY", start="2000-01-01", frequency="q")
let cpi = hayfred::fred("CPIAUCSL", api_key="YOUR_API_KEY", start="2010-01-01")

let search = hayfred::fred_search("unemployment rate", api_key="YOUR_API_KEY", limit=10)
let info = hayfred::fred_info("UNRATE", api_key="YOUR_API_KEY")
```

## Functions

- `hayfred::fred(series_id, api_key, start?, end?, frequency?)` — returns a DataFrame with `date` and `value`.
- `hayfred::fred_search(text, api_key, limit?)` — returns a DataFrame with matching series.
- `hayfred::fred_info(series_id, api_key)` — returns a dictionary with series metadata.

## License

MIT
