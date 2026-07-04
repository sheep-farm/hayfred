# hayfred

A native [Hayashi](https://github.com/sheep-farm/hayashi) plugin for the [FRED API](https://fred.stlouisfed.org/docs/api/fred/) (Federal Reserve Economic Data, St. Louis Fed).

## Install

```bash
hay install sheep-farm/hayfred
```

## Requirements

A free FRED API key is required. Get one at [https://fred.stlouisfed.org/docs/api/api_key.html](https://fred.stlouisfed.org/docs/api/api_key.html).

You can pass the key as the second argument to every function, or set it globally via the `FRED_API_KEY` environment variable and pass an empty string `""`.

## Usage

Native plugins receive positional arguments. Optional parameters are passed as a dictionary in the last argument.

```hay
import("sheep-farm/hayfred", as=fred)

const FRED_API_KEY = "YOUR_API_KEY"

let gdp = fred::fred("GDP", FRED_API_KEY, {"start": "2000-01-01", "frequency": "q"})
let cpi = fred::fred("CPIAUCSL", FRED_API_KEY, {"start": "2010-01-01"})

let search = fred::fred_search("unemployment rate", FRED_API_KEY, {"limit": 10})
let info = fred::fred_info("UNRATE", FRED_API_KEY)
```

With the environment variable set:

```bash
export FRED_API_KEY="YOUR_API_KEY"
```

```hay
import("sheep-farm/hayfred", as=fred)

let gdp = fred::fred("GDP", "", {"start": "2000-01-01", "frequency": "q"})
let info = fred::fred_info("UNRATE", "")
```

## Series

| Function | Description |
|----------|-------------|
| `fred(series_id, api_key, options?)` | Observations as DataFrame (`date`, `value`) |
| `fred_observations(series_id, api_key, options?)` | Alias for `fred` |
| `fred_info(series_id, api_key)` | Series metadata as dict |
| `fred_categories(series_id, api_key)` | Categories for the series |
| `fred_release(series_id, api_key)` | Release for the series |
| `fred_tags(series_id, api_key)` | Tags for the series |
| `fred_related(series_id, api_key, options?)` | Related series |
| `fred_search(text, api_key, options?)` | Search series by text |
| `fred_search_related_tags(text, tag_names, api_key, options?)` | Related tags for a search |
| `fred_search_tags(text, api_key, options?)` | Tags for a search |
| `fred_vintage_dates(series_id, api_key, options?)` | Vintage dates |
| `fred_updates(api_key, options?)` | Recently updated series |

## Categories

| Function | Description |
|----------|-------------|
| `fred_category(category_id, api_key)` | Category metadata |
| `fred_category_children(category_id, api_key)` | Child categories |
| `fred_category_related(category_id, api_key)` | Related categories |
| `fred_category_series(category_id, api_key, options?)` | Series in category |
| `fred_category_tags(category_id, api_key)` | Tags in category |
| `fred_category_related_tags(category_id, tag_names, api_key, options?)` | Related tags in category |

## Releases

| Function | Description |
|----------|-------------|
| `fred_releases(api_key, options?)` | All releases |
| `fred_releases_dates(api_key, options?)` | Dates for all releases |
| `fred_release_by_id(release_id, api_key)` | Release metadata |
| `fred_release_dates(release_id, api_key, options?)` | Dates for a release |
| `fred_release_series(release_id, api_key, options?)` | Series in a release |
| `fred_release_sources(release_id, api_key)` | Sources for a release |
| `fred_release_tags(release_id, api_key)` | Tags for a release |
| `fred_release_related_tags(release_id, tag_names, api_key, options?)` | Related tags for a release |

## Sources

| Function | Description |
|----------|-------------|
| `fred_sources(api_key, options?)` | All sources |
| `fred_source(source_id, api_key)` | Source metadata |
| `fred_source_releases(source_id, api_key, options?)` | Releases for a source |

## Tags

| Function | Description |
|----------|-------------|
| `fred_tags_list(api_key, options?)` | All tags |
| `fred_related_tags(tag_names, api_key, options?)` | Related tags |
| `fred_tags_series(tag_names, api_key, options?)` | Series matching tags |

## Options

Options are passed as a dictionary. Common keys:

- `start`, `end`: dates in `YYYY-MM-DD` format.
- `frequency`: FRED frequency code (`d`, `w`, `bw`, `m`, `q`, `sa`, `a`).
- `aggregation_method`: `avg`, `sum`, `eop`.
- `units`: `lin`, `chg`, `ch1`, `pch`, `pc1`, `pca`, `log`, `cch`, `cca`.
- `limit`: maximum number of results (default 10, max 1000).
- `order_by`, `sort_order`: search ordering.
- `tag_names`, `search_text`: tag filtering.

## License

MIT
