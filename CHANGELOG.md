# Changelog

All notable changes to this project will be documented in this file.


## 0.6.0

### New DataFrame miscellaneous methods (#26)

Implements the remaining `DataFrame` miscellaneous methods from the Python API:

- `corr(label)` - pairwise Pearson correlation matrix of the numeric columns, with an optional label column
- `mapColumns(columns, function)` - apply a callback (`Series -> Series`) to the given columns
- `mapRows(function)` - apply a callback over the rows; rows are passed as associative arrays and the output schema is inferred from the first returned row
- `serialize(file, format)` / `DataFrame::deserialize(source, format)` - binary (Arrow IPC, default) or JSON round-trip serialization
- Also updates `doc/dataframe.md`, `compatibilty/DataFrame.md`, `php/polars.stubs.php` and adds PHPUnit coverage

### New Series descriptive methods (#7)

Implements the remaining `Series` descriptive methods from the Python API:

- Chunks/memory: `chunkLengths()`, `nChunks()`, `estimatedSize()`, `hasNulls()`, `hasValidity()`
- Masks: `isDuplicated()`, `isUnique()`, `isFirstDistinct()`, `isLastDistinct()`, `isFinite()`, `isInfinite()`, `isIn(other, nullsEqual)` (accepts a `Series` or an array), `isSorted(descending)`
- Dtype bounds: `lowerBound()`, `upperBound()`
- Counts: `uniqueCounts()`, `valueCounts(sort, parallel, countName, normalize)` (returns `DataFrame`)
- `describe()` (returns a `DataFrame` with statistics)
- New `compatibilty/Series.md` descriptive methods tracking table

### New Series modify/select methods (#9)

Implements the remaining `Series` modify/select methods from the Python API:

- In place (return `void`, like Python): `append()`, `extend()`, `clear(n)`, `extendConstant(value, n)`, `set(mask, value)`, `scatter(indices, values)`
- Selection/ordering: `argSort()`, `topK()`, `bottomK()`, `topKBy()`, `bottomKBy()`, `filter()`, `gather()`, `gatherEvery()`, `limit()`, `newFromIndex()`, `rechunk()`, `shift()`, `zipWith()`
- Rounding: `ceil()`, `floor()`, `round()`, `roundSigFigs()`, `truncate()`, `clip()`
- Null/NaN: `dropNans()`, `fillNan()`, `fillNull()` (value or strategy + limit)
- Binning: `cut()`, `qcut()`
- Interpolation: `interpolate()`, `interpolateBy()`
- Shape: `reshape()`, `explode()`, `repeatBy()`, `rle()`, `rleId()`
- Sampling: `sample()`, `shuffle()`
- Misc: `shrinkDtype()`, `shrinkToFit()`, `sql()` (returns `DataFrame`), `toDummies()` (returns `DataFrame`)
- `any_value_to_zval` now renders categorical/enum values as plain strings (no extra quotes), fixing `toArray()` output for `cut()`/`qcut()` results
- New `compatibilty/Series.md` tracking table for the Series Python API

### Windows support
- Build and test the extension on Windows (`windows-latest`, `x86_64-pc-windows-msvc`) in CI for PHP 8.3-8.6; release artifacts now include `*-Windows.dll`
- Enable the previously commented-out Windows entries in the build/test matrices of `.github/workflows/build.yaml` (nightly Rust toolchain on Windows, required for the `abi_vectorcall` ABI enabled in `src/lib.rs`; `rust-lld` linker and `+crt-static` were already configured for Windows)
- CI `test` job now runs the full PHPUnit suite against the built extension on every OS, not just a `php -m` smoke test. It uses the self-contained `phpunit-12.phar` instead of `composer install`, because `php/composer.lock` pins `symfony/*` v8 (via phpbench) which requires PHP >= 8.4 and breaks `composer install` on the PHP 8.3 jobs
- Document Windows requirements and build steps in `README.md` and `doc/index.md`

### Internal
- [Chore] Upgrade underlying `polars`/`polars-ops` from 0.52.0 to 0.55.2 (also bumps `ethnum` to 1.5.3 for rustc compatibility). Adapted internal bindings to the 0.55 API (`PlRefPath`, new `LazyFrame::sink` API, `DataFrame::new_infer_height`, `columns()`, lazy `pivot`, `ExplodeOptions`, `Option<bool>` shuffle in `sample_*`); the PHP-facing API is unchanged.

### PHP 8.6 support
- Build and test the extension for PHP 8.6 in CI (Linux and macOS)
- Bump `ext-php-rs` from 0.15.10 to 0.16.5 (first release line with PHP 8.6 support)
- Bump `ethnum` 1.5.2 -> 1.5.3 in Cargo.lock (1.5.2 no longer compiles on stable Rust >= 1.97, E0512 in its error.rs)
- Fix `DataFrame::writeCsv()` default argument name (`includeHeaders` -> `includeHeader`) to match the parameter name, as required by ext-php-rs 0.16
- Fix remaining ext-php-rs 0.16 incompatibilities: `PhpException::default()` -> `PhpException::from()` in `DataFrame::setColumns()`, non-exhaustive `ArrayKey` matches in `DataFrame`, and `StubLiteral` impl for `Polars\QuantileMethod` enum used as a parameter default
- Linux CI: pass `-flax-vector-conversions` via `CFLAGS`/`BINDGEN_EXTRA_CLANG_ARGS` and pin `LIBCLANG_PATH` to the apt default LLVM (`llvm-config --libdir`) — on ubuntu-26.04 clang-sys otherwise loads the newest libclang, which cannot parse the older clang resource headers used by ext-php-rs's bindgen step (xmmintrin.h errors)
- Fix `DataFrame::setColumns()`: `PhpException::throw()` returns `()` in ext-php-rs 0.16, drop the `.ok()` call

### Add missing arguments in `LazyFrame` class in methods:
- `quantile` - add `interpolation` argument
- `std` and `variance` - change default value from 0 to 1

### New Expr aggregation methods
- [Feature] `Expr::approxNUnique()` — Approximate count of unique values
- [Feature] `Expr::argMax()` — Get the index of the maximum value
- [Feature] `Expr::argMin()` — Get the index of the minimum value
- [Feature] `Expr::bitwiseAnd()` — Bitwise AND aggregation reduction
- [Feature] `Expr::bitwiseOr()` — Bitwise OR aggregation reduction
- [Feature] `Expr::bitwiseXor()` — Bitwise XOR aggregation reduction
- [Feature] `Expr::implode()` — Aggregate values into a list
- [Feature] `Expr::kurtosis()` — Compute excess kurtosis
- [Feature] `Expr::mode()` — Compute the most frequent value
- [Feature] `Expr::quantile()` — Compute quantile with interpolation method
- [Feature] `Expr::skew()` — Compute skewness
- [Feature] `Expr::uniqueCounts()` — Return count of unique values per value
- [Feature] Add `Polars\QuantileMethod` enum for quantile interpolation
- [Feature] Add `Polars\Expr::exclude()` method to exclude columns from multi-column expressions.

### New LazyGroupBy methods
- [Feature] `LazyGroupBy::all()` — Aggregate all values of each group into lists
- [Feature] `LazyGroupBy::having(array $predicates)` — Filter groups with predicates evaluated after aggregation; returns a new `LazyGroupBy` so it can be chained before `agg()`
- [Feature] `LazyGroupBy::len(?string $name = null)` — Number of rows in each group, optionally renaming the resulting column
- [Feature] `LazyGroupBy::mapGroups(callable $function, ?array $schema = null)` — Apply a PHP callable over each group as a new DataFrame; `$schema` maps column names to dtypes (name strings or `Polars\DataType`), defaults to the input schema
- [Feature] `LazyGroupBy::nUnique()` — Count the unique values per group
- [Feature] `LazyGroupBy::quantile($quantile, QuantileMethod $interpolation = QuantileMethod::Nearest)` — Compute the quantile per group

### PIE / Packagist distribution
- [Feature] The extension can now be installed with [PIE](https://github.com/php/pie) from Packagist: `pie install pjpawel/polars-php` (package `pjpawel/polars-php`, `type: php-ext`, provides `ext-polars`)
- Root `composer.json` with the `php-ext` section (`extension-name: polars`, `build-path: pie`, Windows excluded until pre-built binaries exist); `.gitattributes` `export-ignore` keeps the source archive limited to build inputs
- New `pie/config.m4` + `pie/Makefile.frag` bridge the `phpize` / `./configure` / `make` flow used by PIE to `cargo build --release`, producing `modules/polars.so`
- The extension module is now registered as `polars` (previously `polars-php`, which is not a valid PIE extension name), matching `extension_name` in `Cargo.toml`; PIE enables it as `extension=polars`
- CI: new `pie-build` job verifying `pie build pjpawel/polars-php:*@dev` from a path repository
- [Feature] Pre-built binary release assets for PIE (`pre-packaged-binary`): the release pipeline now uploads `php_polars-{tag}_php{majmin}-{arch}-{os}-{libc}[-debug]-{nts|zts}.zip` (containing `polars.so`) for Linux/macOS and `php_polars-{tag}-{majmin}-{nts}-{compiler}-{arch}.zip` (containing the DLL) for Windows, so `pie install pjpawel/polars-php` uses a prebuilt binary when one matches the platform and falls back to a source build otherwise (`php-ext.download-url-method: ["pre-packaged-binary", "composer-default"]`)
- [Feature] Windows PIE assets: PIE-named Windows DLL zips are published on releases, and `os-families-exclude: ["windows"]` was removed from `composer.json`, so `pie install pjpawel/polars-php` works on Windows via the pre-built DLL

## 0.5.0

### Enhanced existing methods
- [Feature] `sort()` — accept array of columns for multi-column sorting, add `maintainOrder` and `multithreaded` parameters
- [Feature] `join()` — add `leftOn`, `rightOn`, `suffix`, `validate`, and `coalesce` parameters
- [Feature] `unpivot()` — add `variableName` and `valueName` parameters
- [Feature] `sample()` — add `fraction` parameter for fractional sampling via `sample_frac()`
- [Feature] `transpose()` — add `columnNames` parameter to specify output column names

### New methods
- [Feature] `toSeries()` — convert single-column DataFrame to Series
- [Feature] `melt()` — alias for `unpivot()` (deprecated name)
- [Feature] `dropInPlace()` — remove and return a column as Series
- [Feature] `replaceColumn()` — replace a column at a given index
- [Feature] `insertColumn()` — insert a column at a given index
- [Feature] `extend()` — append rows from another DataFrame in-place
- [Feature] `selectSeq()` — sequential (non-parallel) version of `select()`
- [Feature] `withColumnsSeq()` — sequential (non-parallel) version of `withColumns()`
- [Feature] `withRowCount()` — deprecated alias for `withRowIndex()`
- [Feature] `setSorted()` — set the sorted flag on a column
- [Feature] `dropNans()` — drop rows containing NaN values
- [Feature] `remove()` — remove a row by index (supports negative indexing)
- [Feature] `toDummies()` — create dummy/one-hot encoded columns
- [Feature] `partitionBy()` — split DataFrame into partitions by column values
- [Feature] `interpolate()` — linearly interpolate null values in all columns
- [Feature] `mergeSorted()` — merge two sorted DataFrames by a key column
- [Feature] `pivot()` — pivot (reshape long to wide) with optional aggregation
- [Feature] `unnest()` — unnest struct columns into separate columns
- [Feature] `joinWhere()` — join with arbitrary predicate expressions (inequality join)
- [Feature] `joinAsof()` — as-of join with strategy (backward/forward/nearest), by columns, and tolerance
- [Feature] `sql()` — execute SQL queries against the DataFrame
- [Feature] Add `Expr::and_()` and `Expr::or_()` bitwise AND/OR operators

## 0.4.0
- [Feature] Add missing aggregation methods for Series class: `argMax()`, `argMin()`, `nanMax()`, `nanMin()`, `maxBy()`, `minBy()`, `mode()`, `implode()`
- [Feature] Add `Series::getFlags()` method to retrieve sorting and optimization flags
- [Feature] Benchmark suite comparing polars-php vs pure PHP (PHPBench) for DataFrame creation, CSV I/O, aggregations, filtering, sorting, joins, and column access
