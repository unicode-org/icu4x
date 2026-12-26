package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface DateTimeFieldUnstableLib: Library {
}
/**
 * Date or time fields whose display names can be localized via [DateTimeFieldNamesUnstable].
 *
 * Matches the 12 ECMA-402 `Intl.DisplayNames` `type: "dateTimeField"` field codes.
 *
 * See the [Rust documentation for `DateTimeField`](https://docs.rs/icu/2.4.0/icu/datetime/enum.DateTimeField.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
*/
enum class DateTimeFieldUnstable {
    Era,
    Year,
    Quarter,
    Month,
    WeekOfYear,
    Weekday,
    Day,
    DayPeriod,
    Hour,
    Minute,
    Second,
    TimeZoneName;

    fun toNative(): Int {
        return this.ordinal
    }


    companion object {
        internal val libClass: Class<DateTimeFieldUnstableLib> = DateTimeFieldUnstableLib::class.java
        internal val lib: DateTimeFieldUnstableLib = Native.load("icu4x", libClass) 
        fun fromNative(native: Int): DateTimeFieldUnstable {
            return DateTimeFieldUnstable.entries[native]
        }

        fun default(): DateTimeFieldUnstable {
            return Era
        }
    }
}
