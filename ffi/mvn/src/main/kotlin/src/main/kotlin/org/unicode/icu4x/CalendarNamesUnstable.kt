package org.unicode.icu4x;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface CalendarNamesUnstableLib: Library {
    fun icu4x_CalendarNamesUnstable_destroy_mv1(handle: Pointer)
    fun icu4x_CalendarNamesUnstable_for_calendar_mv1(locale: Pointer, calendar: Slice, write: Pointer): OptionUnit
    fun icu4x_CalendarNamesUnstable_for_calendar_with_provider_mv1(provider: Pointer, locale: Pointer, calendar: Slice, write: Pointer): ResultUnitInt
}
/**
 * An ICU4X object for looking up localized display names for Unicode `-u-ca` calendar
 * identifiers (such as `"gregory"`, `"buddhist"`, or `"islamic-umalqura"`).
 *
 * See the [Rust documentation for `CalendarDisplayName`](https://docs.rs/icu/2.4.0/icu/calendar/struct.CalendarDisplayName.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CalendarNamesUnstable internal constructor (
    internal val handle: Pointer,
    // These ensure that anything that is borrowed is kept alive and not cleaned
    // up by the garbage collector.
    internal val selfEdges: List<Any>,
    internal var owned: Boolean,
)  {

    init {
        if (this.owned) {
            this.registerCleaner()
        }
    }

    private class CalendarNamesUnstableCleaner(val handle: Pointer, val lib: CalendarNamesUnstableLib) : Runnable {
        override fun run() {
            lib.icu4x_CalendarNamesUnstable_destroy_mv1(handle)
        }
    }
    private fun registerCleaner() {
        CLEANER.register(this, CalendarNamesUnstable.CalendarNamesUnstableCleaner(handle, CalendarNamesUnstable.lib));
    }

    companion object {
        internal val libClass: Class<CalendarNamesUnstableLib> = CalendarNamesUnstableLib::class.java
        internal val lib: CalendarNamesUnstableLib = Native.load("icu4x", libClass)
        @JvmStatic
        
        /**
         * Looks up the localized display name for a Unicode `-u-ca` calendar identifier using
         * compiled data.
         *
         * Returns `None` if `calendar` is not a supported Unicode calendar identifier or if the
         * locale has no display name for the calendar.
         *
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/calendar/struct.CalendarDisplayName.html#method.try_new) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forCalendar(locale: Locale, calendar: String): String? {
            val calendarSliceMemory = PrimitiveArrayTools.borrowUtf8(calendar)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_CalendarNamesUnstable_for_calendar_mv1(locale.handle, calendarSliceMemory.slice, write);
            try {
                
                returnVal.option() ?: return null

                val returnString = DW.writeToString(write)
                return returnString
                                        
            } finally {
                calendarSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the localized display name for a Unicode `-u-ca` calendar identifier using a
         * particular data source.
         *
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/calendar/struct.CalendarDisplayName.html#method.try_new) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forCalendarWithProvider(provider: DataProvider, locale: Locale, calendar: String): Result<String> {
            val calendarSliceMemory = PrimitiveArrayTools.borrowUtf8(calendar)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_CalendarNamesUnstable_for_calendar_with_provider_mv1(provider.handle, locale.handle, calendarSliceMemory.slice, write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                calendarSliceMemory.close()
            }
        }
    }

}