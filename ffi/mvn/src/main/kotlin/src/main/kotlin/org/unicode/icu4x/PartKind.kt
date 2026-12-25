package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface PartKindLib: Library {
    fun icu4x_PartKind_category_mv1(inner: Int): Int
    fun icu4x_PartKind_as_str_mv1(inner: Int): OptionSlice
}
/**
 * The kind of a [PartSpan], corresponding to `writeable::Part`.
 *
 * Discriminants are grouped by [PartCategory] using `(category << 8) | element`
 * (a 256-slot block per category, leaving gaps for future additions within each category).
 *
 * See the [Rust documentation for `Part`](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
*/
enum class PartKind(val inner: Int) {
    Unknown(0),
    WriteableError(256),
    ListElement(512),
    ListLiteral(513),
    DecimalDigitsInteger(768),
    DecimalDigitsFraction(769),
    DecimalSymbolsPlusSign(1024),
    DecimalSymbolsMinusSign(1025),
    DecimalSymbolsGroup(1026),
    DecimalSymbolsDecimal(1027),
    DatetimeEra(1280),
    DatetimeYear(1281),
    DatetimeRelatedYear(1282),
    DatetimeYearName(1283),
    DatetimeMonth(1284),
    DatetimeDay(1285),
    DatetimeExtendedYear(1286),
    DatetimeJulianDay(1287),
    DatetimeWeekday(1288),
    DatetimeDayPeriod(1289),
    DatetimeHour(1290),
    DatetimeMinute(1291),
    DatetimeSecond(1292),
    DatetimeTimeZoneName(1293),
    DatetimeRangeStart(1536),
    DatetimeRangeEnd(1537),
    RelativetimeLiteral(1792),
    RelativetimeNumber(1793),
    DurationLiteral(2048),
    DurationYear(2049),
    DurationMonth(2050),
    DurationWeek(2051),
    DurationDay(2052),
    DurationHour(2053),
    DurationMinute(2054),
    DurationSecond(2055),
    DurationMillisecond(2056),
    DurationMicrosecond(2057),
    DurationNanosecond(2058),
    PercentPercentSign(2304),
    PercentApproximatelySign(2305),
    DecimalCompactCompact(2560);

    fun toNative(): Int {
        return this.inner
    }


    companion object {
        internal val libClass: Class<PartKindLib> = PartKindLib::class.java
        internal val lib: PartKindLib = Native.load("icu4x", libClass)
        fun fromNative(native: Int): PartKind {
            return when (native) {
                0 -> Unknown
                256 -> WriteableError
                512 -> ListElement
                513 -> ListLiteral
                768 -> DecimalDigitsInteger
                769 -> DecimalDigitsFraction
                1024 -> DecimalSymbolsPlusSign
                1025 -> DecimalSymbolsMinusSign
                1026 -> DecimalSymbolsGroup
                1027 -> DecimalSymbolsDecimal
                1280 -> DatetimeEra
                1281 -> DatetimeYear
                1282 -> DatetimeRelatedYear
                1283 -> DatetimeYearName
                1284 -> DatetimeMonth
                1285 -> DatetimeDay
                1286 -> DatetimeExtendedYear
                1287 -> DatetimeJulianDay
                1288 -> DatetimeWeekday
                1289 -> DatetimeDayPeriod
                1290 -> DatetimeHour
                1291 -> DatetimeMinute
                1292 -> DatetimeSecond
                1293 -> DatetimeTimeZoneName
                1536 -> DatetimeRangeStart
                1537 -> DatetimeRangeEnd
                1792 -> RelativetimeLiteral
                1793 -> RelativetimeNumber
                2048 -> DurationLiteral
                2049 -> DurationYear
                2050 -> DurationMonth
                2051 -> DurationWeek
                2052 -> DurationDay
                2053 -> DurationHour
                2054 -> DurationMinute
                2055 -> DurationSecond
                2056 -> DurationMillisecond
                2057 -> DurationMicrosecond
                2058 -> DurationNanosecond
                2304 -> PercentPercentSign
                2305 -> PercentApproximatelySign
                2560 -> DecimalCompactCompact
                else -> throw RuntimeException("Failed to find variant ${native} of type PartKind")
            }
        }

        fun default(): PartKind {
            return Unknown
        }
    }
    
    /**
     * Returns the [PartCategory] of this [PartKind].
     *
     * See the [Rust documentation for `category`](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html#structfield.category) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun category(): PartCategory {
        
        val returnVal = lib.icu4x_PartKind_category_mv1(this.toNative());
        return (PartCategory.fromNative(returnVal))
    }
    
    /**
     * Returns the string value of this [PartKind], corresponding to
     * [writeable::Part::value] (for example `"element"`, `"literal"`, `"integer"`).
     *
     * Returns `None` for [PartKind::Unknown] or if the corresponding component feature
     * is not enabled in this build.
     *
     * See the [Rust documentation for `value`](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html#structfield.value) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun asStr(): String? {
        
        val returnVal = lib.icu4x_PartKind_as_str_mv1(this.toNative());
        
        val intermediateOption = returnVal.option() ?: return null
            return PrimitiveArrayTools.getUtf8(intermediateOption)
                                
    }
}
