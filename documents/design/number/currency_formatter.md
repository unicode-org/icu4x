# Currency formatter

| | |
|---|---|
| Author | Younies Mahmoud ([@younies](https://github.com/younies)) |
| Status | Implemented in `icu_experimental`; graduation is tracked in [#8159] |
| Implementation | [Currency formatter and tests][code] at `0b53a2a1cb` (December 19, 2026) |

`CurrencyFormatter` formats amounts in one currency for one locale. The currency
sets the default precision. The locale determines how to write the number and
where to put the currency. Formatting `12345.67` in `en-US` gives `$12,345.67`
for USD but `¥12,346` for JPY. It does not convert between currencies.

```rust
use icu::experimental::dimension::currency::formatter::CurrencyFormatter;
use icu::locale::locale;
use icu::locale::preferences::extensions::unicode::keywords::currency;
use writeable::assert_writeable_eq;

let fmt = CurrencyFormatter::try_new_symbol(
    locale!("en-US").into(),
    currency!("USD"),
    Default::default(),
)
.unwrap();
let value = "12345.67".parse().unwrap();
assert_writeable_eq!(fmt.format_fixed_decimal(&value), "$12,345.67");
```

## Design

### The constructor chooses the currency and display style

An app that displays USD prices with a symbol can reuse one formatter without
loading other symbols or any currency names. An app that displays several
currencies uses one formatter per currency.

`CurrencyFormatter<V>` wraps a number formatter. `V` is `DecimalFormatter` for
full numbers or `CompactDecimalFormatter` for compact short and long forms.
The constructor determines which data the provider must supply. For example,
the ISO code constructors require neither currency names nor symbols.

| Display style | Full number | Compact short | Compact long |
|---|---|---|---|
| Symbol | `try_new_symbol` | `try_new_compact_symbol` | `try_new_compact_long_symbol` |
| Narrow symbol | `try_new_symbol_narrow` | `try_new_compact_symbol_narrow` | `try_new_compact_long_symbol_narrow` |
| ISO code | `try_new_code` | `try_new_compact_code` | `try_new_compact_long_code` |
| Name | `try_new_name` | `try_new_compact_name` | `try_new_compact_long_name` |
| No currency | `try_new_no_currency` | Not available | Not available |

Each constructor has compiled-data, `_unstable`, and `_with_buffer_provider`
versions. All take `CurrencyFormatterPreferences` (locale and numbering system,
`-u-nu`) and a `CurrencyType`. Even `try_new_no_currency` needs the currency
for rounding and separators.

`CurrencyFormatterOptions::usage` selects `Standard` or `Accounting`. Name
constructors take no options: CLDR has no separate accounting pattern for names.

In `en-US`, the same CAD amount can appear as `CA$12,345.67` (symbol) or
`$12,345.67` (narrow symbol). Compact short and long refer to the **number**,
not the symbol: `$12K` and `$12 thousand` for `12345.67` USD.

### Formatting an amount

Full and compact formatters share one method:
`format_fixed_decimal(&self, value: &Decimal) -> impl Writeable + Display`.
It accepts a borrowed `Decimal`, not a primitive integer or float. `Writeable`
lets callers write the result without allocating an intermediate string. The
formatter still clones the amount to round it without changing the input.
That copy can allocate for large amounts.

```mermaid
flowchart LR
    accTitle: Formatting a currency amount
    accDescr: The pattern combines the rounded number and the currency.
    A[Amount] --> R[Currency rounding]
    R --> N[Number formatter]
    N -->|"{0}"| P[Currency pattern]
    C[Currency data] -->|"{1}"| P
    P --> O[Output]
```

The number formatter handles the absolute value. The currency formatter fills
`{0}` with the number and `{1}` with the currency, where present:

- **Symbol or code:** If a letter would touch the number, the formatter looks
  for the `alphaNextToNumber` pattern. In `en-US`, compare `USD 12,345.67` with
  `CA$12,345.67`. Data generation records which ends of the symbol are letters
  so the formatter need not classify characters at runtime.
- **Name:** The formatted number, not the raw input, determines the plural
  form of the name and the pattern that joins it to the number, as in
  `12,345.67 US dollars`.
- **No currency:** The formatter uses CLDR's `noCurrency` pattern rather than
  deleting the symbol from a regular pattern and leaving its spacing behind.

An explicit negative pattern carries the sign, as in `($12,345.67)` for
accounting in `en-US` or `CHF-12'345.67` in `de-CH`. Otherwise the formatter
applies the localized sign to the whole result, as in `-$12,345.67`.

### Precision and compact notation

The constructor looks up the currency's fraction digits and rounding increment
in CLDR's supplemental data. The default is two fraction digits. JPY uses
none, and BHD uses three: `12345.67` becomes `12,345.670` without a symbol in
`en-US`. Currency rounding breaks ties away from zero (half-expand), the
ECMA-402 default. [UTS #35 Part 3][uts35] defaults to half-even.

Compact formatting currently applies currency precision **before** compact
rounding. The first step can lose information: for `0.00831765` USD in `en`,
ICU4X produces `$0.01`. Applying only the compact rule, as ICU4J does, gives
`$0.0083`. The compact formatter also combines decimal compact patterns with
ordinary currency patterns instead of using CLDR's short currency patterns.
This can change spacing, sign placement, or the position of the symbol.

### Decimal and grouping separators

A provider wrapper supplies `DecimalSymbols` to the number formatter. This
keeps currency rules out of the decimal formatting API. For each separator,
the order of precedence is:

1. The currency's override in the locale. In `pt-PT`, PTE uses `$` as the
   decimal separator: `12,345$67`.
2. The locale's override for all currencies. `fr-CH` uses `.` for the decimal
   separator (`1.20 €`), and `de-AT` uses `.` for grouping (`-€ 1.230,05`).
3. The locale's ordinary decimal or grouping separator.

Compact formatting skips step 1 ([#8454], [CLDR-19798]) but uses steps 2 and 3.
For example, `fr-CH` keeps the decimal point in `1.2 M €`. See [#8300] for the
provider design.

### Symbol and name fallback

Data generation resolves a missing narrow symbol to the standard symbol
([#8486]). The formatter makes one symbol request for the selected width.
It distinguishes a missing entry from two explicit CLDR values:

| Symbol lookup | Full number | Compact number |
|---|---|---|
| No entry after locale fallback | ISO code | ISO code |
| Symbol equals the ISO code | ISO code | ISO code |
| Explicitly no symbol (U+200B) | `noCurrency` pattern | ISO code ([#8489]) |

Why keep an entry when the symbol equals the code? In `en-AU`, dropping the
`USD` entry would let lookup reach `en-001` and return `US$` instead. A shared
payload with an ISO-code flag stops that fallback ([#8652]).

Both the ISO-code payload and the explicit no-symbol entry have empty text,
so the formatter checks the flag first. In `pt-PT`, the `$` separator already
identifies PTE in `12,345$67`. Compact formatting skips that separator, so it
shows the code instead: `1,3 mil PTE` for `1299`.

A missing **name** uses the name pattern, not the symbol pattern. In `en-US`,
XYZ gives `12,345.67 XYZ` as a name and `XYZ 12,345.67` as a symbol.

### Data layout and size

The formatter uses seven currency markers. Standard and accounting formats
share an index when their patterns match. Marker attributes select a currency
and, for symbols, a width. The name style needs plural rules; compact numbers
also need plural rules and compact patterns.

| Marker | Key | Contents | Baked bytes |
|---|---|---|---:|
| `CurrencyEssentialsV1` | Locale, optional numbering system | Standard and accounting patterns | 3,287 |
| `CurrencySymbolsV1` | Locale and `USD` (short) or `USDn` (narrow) | Symbol, letter flags and ISO-code flag | 43,408 |
| `CurrencyExtendedDataV1` | Locale and currency | Names by plural category | 2,285,745 |
| `CurrencyPatternsDataV1` | Locale | Patterns joining numbers and names | 310 |
| `CurrencyPatternsNoCurrencyV1` | Locale, optional numbering system | Patterns without a currency | 1,286 |
| `CurrencyFractionsV1` | Singleton | Standard and cash precision by currency | 411 |
| `CurrencyDecimalSymbolsV1` | Locale, optional numbering system and currency | Decimal symbols with separator overrides | 654 |

The [baked sizes][sizes] count lookup tables and unique payloads across all
shipped locales, not memory per formatter. For example, 3,034 symbol
identifiers share 828 payloads. Equal short and narrow symbols share storage
but still have separate keys. The separator marker has 13 identifiers: 11
currency overrides and two locale-wide overrides.

## ECMA-402

The Rust API covers part of `Intl.NumberFormat` with `style: "currency"`:

| `Intl.NumberFormat` | ICU4X |
|---|---|
| `currencyDisplay` | Constructor choice, not a runtime option ([#7785]) |
| `currencySign` | `CurrencyFormatterOptions::usage` except for names ([#7786]) |
| `notation: "compact"` and `compactDisplay` | Compact short and long constructors |
| Digit and rounding options, `signDisplay` | No caller overrides |
| `formatToParts` | No currency part yet ([#8455], [#8743]) |
| `notation: "scientific"` and `"engineering"` | Not supported |

## Conformance testing

Conformance testing needs two kinds of coverage:

- **Broad coverage:** The [proposed ICU4X runner][runner] compares results
  against the [CLDR currency tests][cldr-tests] across locales, currencies,
  amounts, and styles. A mismatch with ICU4J, which supplies the expected
  strings, does not always mean an ICU4X bug. In the [German example][report]
  for `0` USD, ICU4J leaves a trailing no-break space. ICU4X follows CLDR's
  `noCurrency` pattern and returns `0,00`.
- **Feature-based coverage:** Each small test file targets a specific rule in
  UTS #35. The broad suite omits `fr-CH` and `de-AT`, so it cannot catch
  regressions in their currency separators. Draft CLDR tests cover
  [decimal separators][currency-decimal], [grouping separators][currency-group],
  and [compact symbol spacing][compact-spacing]. The runner does not yet
  include these tests.

## Limitations and work in progress

- **Input:** `Decimal` carries a precision that the currency formatter may
  override. [#8146] discusses other input types. The formatter applies the
  currency's rounding rules internally but does not expose them to callers
  ([#8971]).
- **Cash:** The data includes cash digits and increments, but the formatter
  uses the standard values ([#8153]). [#9003] and [#9004] propose separate
  options for the sign pattern and cash rounding.
- **Names:** The constructors load the root name pattern instead of the
  locale's. This adds a space in `ja`, for example. The ISO-code fallback for a
  missing name always uses the `other` pattern.
- **Patterns:** Name patterns use the default numbering system ([#3838]).
  Per-currency patterns such as EUR in `en-150` are ignored ([#5480]).
- **Currencies:** Support for non-ISO currencies and digital tokens is tracked
  in [#8327].
- **FFI:** [#8973] proposes experimental bindings. They are not on `main` yet.

## Related CLDR discussions

- ISO codes and `alphaNextToNumber` ([CLDR-19649]).
- Symbols that double as decimal separators ([CLDR-19771]).
- Which formats use currency separators ([CLDR-19825]).
- The `0` pattern in compact currency formats ([CLDR-19633]).

[code]: https://github.com/unicode-org/icu4x/tree/0b53a2a1cbe7214c9b170e24e5157e0966c67bb0/components/experimental/src/dimension/currency
[uts35]: https://www.unicode.org/reports/tr35/tr35-numbers.html#Currencies
[sizes]: https://github.com/unicode-org/icu4x/blob/0b53a2a1cbe7214c9b170e24e5157e0966c67bb0/provider/data/experimental/fingerprints.csv
[cldr-tests]: https://github.com/unicode-org/cldr/tree/main/common/testData/currency
[runner]: https://github.com/unicode-org/conformance/pull/567
[report]: https://github.com/unicode-org/conformance/blob/eeae7e710811a1b9d9f371882d3373740aea153f/docs/currency_fmt_icu4x.md#one-example-per-cause
[currency-decimal]: https://github.com/unicode-org/cldr/pull/6258
[currency-group]: https://github.com/unicode-org/cldr/pull/6259
[compact-spacing]: https://github.com/unicode-org/cldr/pull/6261
[#3838]: https://github.com/unicode-org/icu4x/issues/3838
[#5480]: https://github.com/unicode-org/icu4x/issues/5480
[#7785]: https://github.com/unicode-org/icu4x/issues/7785
[#7786]: https://github.com/unicode-org/icu4x/issues/7786
[#8146]: https://github.com/unicode-org/icu4x/issues/8146
[#8153]: https://github.com/unicode-org/icu4x/issues/8153
[#8159]: https://github.com/unicode-org/icu4x/issues/8159
[#8300]: https://github.com/unicode-org/icu4x/issues/8300
[#8327]: https://github.com/unicode-org/icu4x/issues/8327
[#8454]: https://github.com/unicode-org/icu4x/issues/8454
[#8455]: https://github.com/unicode-org/icu4x/issues/8455
[#8486]: https://github.com/unicode-org/icu4x/issues/8486
[#8489]: https://github.com/unicode-org/icu4x/pull/8489
[#8652]: https://github.com/unicode-org/icu4x/pull/8652
[#8743]: https://github.com/unicode-org/icu4x/issues/8743
[#8971]: https://github.com/unicode-org/icu4x/issues/8971
[#8973]: https://github.com/unicode-org/icu4x/pull/8973
[#9003]: https://github.com/unicode-org/icu4x/pull/9003
[#9004]: https://github.com/unicode-org/icu4x/pull/9004
[CLDR-19633]: https://unicode-org.atlassian.net/browse/CLDR-19633
[CLDR-19649]: https://unicode-org.atlassian.net/browse/CLDR-19649
[CLDR-19771]: https://unicode-org.atlassian.net/browse/CLDR-19771
[CLDR-19798]: https://unicode-org.atlassian.net/browse/CLDR-19798
[CLDR-19825]: https://unicode-org.atlassian.net/browse/CLDR-19825
