package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface DateTimeFieldLib: Library {
}
/**
 * Date or time fields whose display names can be localized via [DateTimeFieldDisplayName].
 *
 * Matches the 12 ECMA-402 `Intl.DisplayNames` `type: "dateTimeField"` field codes.
 *
 * See the [Rust documentation for `DateTimeField`](https://docs.rs/icu/2.4.0/icu/datetime/enum.DateTimeField.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
*/
enum class DateTimeField {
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
        internal val libClass: Class<DateTimeFieldLib> = DateTimeFieldLib::class.java
        internal val lib: DateTimeFieldLib = Native.load("icu4x", libClass) 
        fun fromNative(native: Int): DateTimeField {
            return DateTimeField.entries[native]
        }

        fun default(): DateTimeField {
            return Era
        }
    }
}
