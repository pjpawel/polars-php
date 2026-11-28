## Series `Polars\Series`
[Reference](https://docs.pola.rs/api/python/stable/reference/series/modify_select.html)

| Python method name | PHP method name  | Is implemented? | Is tested? | Differences                                                                                              |
|--------------------|------------------|-----------------|------------|----------------------------------------------------------------------------------------------------------|
| __getitem__        | offsetGet        | [X]             | [X]        |                                                                                                          |
| alias              | alias            | [X]             | [X]        |                                                                                                          |
| append             | append           | [X]             | [X]        | In place, like Python (returns void)                                                                      |
| arg_sort           | argSort          | [X]             | [X]        |                                                                                                          |
| backward_fill      | fillNullBackward | [X]             | [X]        |                                                                                                          |
| bottom_k           | bottomK          | [X]             | [X]        |                                                                                                          |
| bottom_k_by        | bottomKBy        | [X]             | [X]        | Python param `reverse`                                                                                    |
| cast               | cast             | [X]             | [X]        |                                                                                                          |
| ceil               | ceil             | [X]             | [X]        |                                                                                                          |
| clear              | clear            | [X]             | [X]        | In place (returns void); keeps the first `n` elements, retains dtype                                     |
| clip               | clip             | [X]             | [X]        | Bounds are nullable (`clip(lowerBound: x, upperBound: y)`)                                               |
| clone              | copy             | [X]             | [X]        |                                                                                                          |
| cut                | cut              | [X]             | [X]        |                                                                                                          |
| drop_nans          | dropNans         | [X]             | [X]        |                                                                                                          |
| drop_nulls         | dropNulls        | [X]             | [X]        |                                                                                                          |
| explode            | explode          | [X]             | [X]        |                                                                                                          |
| extend             | extend           | [X]             | [X]        | In place, like Python (returns void)                                                                      |
| extend_constant    | extendConstant   | [X]             | [X]        | In place, like Python (returns void)                                                                      |
| fill_nan           | fillNan          | [X]             | [X]        |                                                                                                          |
| fill_null          | fillNull         | [X]             | [X]        | `fillNull(value: v)` or `fillNull(strategy: "forward"\|"backward"\|"min"\|"max"\|"mean"\|"zero"\|"one", limit: n)` |
| filter             | filter           | [X]             | [X]        | Takes a boolean `Series` mask                                                                             |
| floor              | floor            | [X]             | [X]        |                                                                                                          |
| forward_fill       | fillNullForward  | [X]             | [X]        |                                                                                                          |
| gather             | gather           | [X]             | [X]        | `nullOnOob` maps out-of-bounds indices to null                                                            |
| gather_every       | gatherEvery      | [X]             | [X]        |                                                                                                          |
| head               | head             | [X]             | [X]        |                                                                                                          |
| interpolate        | interpolate      | [X]             | [X]        | `method`: `linear` (default) or `nearest`                                                                 |
| interpolate_by     | interpolateBy    | [X]             | [X]        |                                                                                                          |
| item               | item             | [X]             | [X]        |                                                                                                          |
| limit              | limit            | [X]             | [X]        | Alias of `head`                                                                                           |
| new_from_index     | newFromIndex     | [X]             | [X]        | Fills the new Series with the value at `index` (like Python)                                             |
| qcut               | qcut             | [X]             | [X]        |                                                                                                          |
| rechunk            | rechunk          | [X]             | [X]        | `rechunk(inPlace: true)` mutates and returns null, otherwise returns a new Series                         |
| rename             | rename           | [X]             | [X]        |                                                                                                          |
| repeat_by          | repeatBy         | [X]             | [X]        | Returns a List Series                                                                                     |
| reshape            | reshape          | [X]             | [X]        | `-1` infers the dimension; multi-dim result is an Array Series                                            |
| reverse            | reverse          | [X]             | [X]        |                                                                                                          |
| rle                | rle              | [X]             | [X]        | Returns a struct Series with `len`/`run` fields                                                           |
| rle_id             | rleId            | [X]             | [X]        |                                                                                                          |
| round              | round            | [X]             | [X]        | `mode`: `halfToEven` (default), `halfAwayFromZero`, `toZero`                                              |
| round_sig_figs     | roundSigFigs     | [X]             | [X]        |                                                                                                          |
| sample             | sample           | [X]             | [X]        | `sample(n: int)` or `sample(fraction: float, withReplacement: bool, shuffle: bool, seed: int)`             |
| scatter            | scatter          | [X]             | [X]        | In place, like Python (returns void)                                                                      |
| set                | set              | [X]             | [X]        | In place, like Python (returns void); sets `value` where the boolean mask is true                         |
| shift              | shift            | [X]             | [X]        | Optional `fillValue` fills the shifted-in nulls                                                           |
| shrink_dtype       | shrinkDtype      | [X]             | [X]        |                                                                                                          |
| shrink_to_fit      | shrinkToFit      | [X]             | [X]        | In place (returns void)                                                                                   |
| shuffle            | shuffle          | [X]             | [X]        | Optional `seed`                                                                                           |
| slice              | slice            | [X]             | [X]        |                                                                                                          |
| sort               | sort             | [X]             | [X]        |                                                                                                          |
| sql                | sql              | [X]             | [X]        | Returns a `DataFrame`; the Series is registered as table `self` (or `tableName`)                         |
| tail               | tail             | [X]             | [X]        |                                                                                                          |
| to_dummies         | toDummies        | [X]             | [X]        | Returns a `DataFrame`                                                                                     |
| top_k              | topK             | [X]             | [X]        |                                                                                                          |
| top_k_by           | topKBy           | [X]             | [X]        | Python param `reverse`                                                                                    |
| truncate           | truncate         | [X]             | [X]        | Truncates toward zero (numeric rounding op), like Python                                                  |
| unique             | unique           | [X]             | [X]        |                                                                                                          |
| zip_with           | zipWith          | [X]             | [X]        | Where mask is true the value from this Series is kept, otherwise from `other`                            |
