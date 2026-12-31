package org.unicode.icu4x;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface DateTimeFieldNamesUnstableLib: Library {
    fun icu4x_DateTimeFieldNamesUnstable_destroy_mv1(handle: Pointer)
    fun icu4x_DateTimeFieldNamesUnstable_long_era_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_long_era_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_long_year_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_long_year_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_long_quarter_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_long_quarter_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_long_month_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_long_month_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_long_week_of_year_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_long_week_of_year_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_long_weekday_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_long_weekday_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_long_day_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_long_day_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_long_day_period_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_long_day_period_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_long_hour_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_long_hour_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_long_minute_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_long_minute_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_long_second_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_long_second_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_short_era_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_short_era_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_short_year_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_short_year_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_short_quarter_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_short_quarter_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_short_month_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_short_month_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_short_week_of_year_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_short_week_of_year_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_short_weekday_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_short_weekday_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_short_day_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_short_day_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_short_day_period_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_short_day_period_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_short_hour_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_short_hour_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_short_minute_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_short_minute_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_short_second_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_short_second_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_narrow_era_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_narrow_era_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_narrow_year_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_narrow_year_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_narrow_quarter_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_narrow_quarter_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_narrow_month_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_narrow_month_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_narrow_weekday_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_narrow_weekday_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_narrow_day_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_narrow_day_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_narrow_day_period_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_narrow_day_period_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_narrow_hour_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_narrow_hour_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_narrow_minute_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_narrow_minute_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_narrow_second_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_narrow_second_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_mv1(locale: Pointer, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_with_provider_mv1(provider: Pointer, locale: Pointer, write: Pointer): ResultUnitInt
}
/**
 * An ICU4X object for looking up localized date and time field display names.
 *
 * See the [Rust documentation for `DateTimeFieldDisplayName`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class DateTimeFieldNamesUnstable internal constructor (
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

    private class DateTimeFieldNamesUnstableCleaner(val handle: Pointer, val lib: DateTimeFieldNamesUnstableLib) : Runnable {
        override fun run() {
            lib.icu4x_DateTimeFieldNamesUnstable_destroy_mv1(handle)
        }
    }
    private fun registerCleaner() {
        CLEANER.register(this, DateTimeFieldNamesUnstable.DateTimeFieldNamesUnstableCleaner(handle, DateTimeFieldNamesUnstable.lib));
    }

    companion object {
        internal val libClass: Class<DateTimeFieldNamesUnstableLib> = DateTimeFieldNamesUnstableLib::class.java
        internal val lib: DateTimeFieldNamesUnstableLib = Native.load("icu4x", libClass)
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the era field using compiled data.
         *
         * See the [Rust documentation for `try_new_long_era`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_era) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longEra(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_era_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the era field using a data provider.
         *
         * See the [Rust documentation for `try_new_long_era`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_era) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longEraWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_era_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the year field using compiled data.
         *
         * See the [Rust documentation for `try_new_long_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_year) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longYear(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_year_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the year field using a data provider.
         *
         * See the [Rust documentation for `try_new_long_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_year) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longYearWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_year_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the quarter field using compiled data.
         *
         * See the [Rust documentation for `try_new_long_quarter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_quarter) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longQuarter(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_quarter_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the quarter field using a data provider.
         *
         * See the [Rust documentation for `try_new_long_quarter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_quarter) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longQuarterWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_quarter_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the month field using compiled data.
         *
         * See the [Rust documentation for `try_new_long_month`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_month) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longMonth(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_month_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the month field using a data provider.
         *
         * See the [Rust documentation for `try_new_long_month`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_month) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longMonthWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_month_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the week of year field using compiled data.
         *
         * See the [Rust documentation for `try_new_long_week_of_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_week_of_year) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longWeekOfYear(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_week_of_year_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the week of year field using a data provider.
         *
         * See the [Rust documentation for `try_new_long_week_of_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_week_of_year) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longWeekOfYearWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_week_of_year_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the weekday field using compiled data.
         *
         * See the [Rust documentation for `try_new_long_weekday`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_weekday) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longWeekday(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_weekday_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the weekday field using a data provider.
         *
         * See the [Rust documentation for `try_new_long_weekday`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_weekday) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longWeekdayWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_weekday_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the day field using compiled data.
         *
         * See the [Rust documentation for `try_new_long_day`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_day) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longDay(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_day_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the day field using a data provider.
         *
         * See the [Rust documentation for `try_new_long_day`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_day) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longDayWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_day_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the day period field using compiled data.
         *
         * See the [Rust documentation for `try_new_long_day_period`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_day_period) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longDayPeriod(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_day_period_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the day period field using a data provider.
         *
         * See the [Rust documentation for `try_new_long_day_period`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_day_period) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longDayPeriodWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_day_period_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the hour field using compiled data.
         *
         * See the [Rust documentation for `try_new_long_hour`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_hour) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longHour(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_hour_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the hour field using a data provider.
         *
         * See the [Rust documentation for `try_new_long_hour`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_hour) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longHourWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_hour_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the minute field using compiled data.
         *
         * See the [Rust documentation for `try_new_long_minute`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_minute) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longMinute(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_minute_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the minute field using a data provider.
         *
         * See the [Rust documentation for `try_new_long_minute`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_minute) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longMinuteWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_minute_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the second field using compiled data.
         *
         * See the [Rust documentation for `try_new_long_second`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_second) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longSecond(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_second_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the second field using a data provider.
         *
         * See the [Rust documentation for `try_new_long_second`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_second) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longSecondWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_second_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the time zone name field using compiled data.
         *
         * See the [Rust documentation for `try_new_long_time_zone_name`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_time_zone_name) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longTimeZoneName(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for the time zone name field using a data provider.
         *
         * See the [Rust documentation for `try_new_long_time_zone_name`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_time_zone_name) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun longTimeZoneNameWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the era field using compiled data.
         *
         * See the [Rust documentation for `try_new_short_era`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_era) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortEra(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_era_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the era field using a data provider.
         *
         * See the [Rust documentation for `try_new_short_era`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_era) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortEraWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_era_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the year field using compiled data.
         *
         * See the [Rust documentation for `try_new_short_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_year) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortYear(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_year_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the year field using a data provider.
         *
         * See the [Rust documentation for `try_new_short_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_year) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortYearWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_year_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the quarter field using compiled data.
         *
         * See the [Rust documentation for `try_new_short_quarter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_quarter) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortQuarter(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_quarter_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the quarter field using a data provider.
         *
         * See the [Rust documentation for `try_new_short_quarter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_quarter) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortQuarterWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_quarter_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the month field using compiled data.
         *
         * See the [Rust documentation for `try_new_short_month`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_month) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortMonth(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_month_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the month field using a data provider.
         *
         * See the [Rust documentation for `try_new_short_month`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_month) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortMonthWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_month_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the week of year field using compiled data.
         *
         * See the [Rust documentation for `try_new_short_week_of_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_week_of_year) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortWeekOfYear(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_week_of_year_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the week of year field using a data provider.
         *
         * See the [Rust documentation for `try_new_short_week_of_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_week_of_year) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortWeekOfYearWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_week_of_year_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the weekday field using compiled data.
         *
         * See the [Rust documentation for `try_new_short_weekday`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_weekday) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortWeekday(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_weekday_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the weekday field using a data provider.
         *
         * See the [Rust documentation for `try_new_short_weekday`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_weekday) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortWeekdayWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_weekday_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the day field using compiled data.
         *
         * See the [Rust documentation for `try_new_short_day`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_day) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortDay(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_day_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the day field using a data provider.
         *
         * See the [Rust documentation for `try_new_short_day`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_day) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortDayWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_day_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the day period field using compiled data.
         *
         * See the [Rust documentation for `try_new_short_day_period`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_day_period) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortDayPeriod(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_day_period_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the day period field using a data provider.
         *
         * See the [Rust documentation for `try_new_short_day_period`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_day_period) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortDayPeriodWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_day_period_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the hour field using compiled data.
         *
         * See the [Rust documentation for `try_new_short_hour`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_hour) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortHour(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_hour_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the hour field using a data provider.
         *
         * See the [Rust documentation for `try_new_short_hour`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_hour) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortHourWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_hour_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the minute field using compiled data.
         *
         * See the [Rust documentation for `try_new_short_minute`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_minute) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortMinute(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_minute_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the minute field using a data provider.
         *
         * See the [Rust documentation for `try_new_short_minute`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_minute) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortMinuteWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_minute_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the second field using compiled data.
         *
         * See the [Rust documentation for `try_new_short_second`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_second) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortSecond(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_second_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the second field using a data provider.
         *
         * See the [Rust documentation for `try_new_short_second`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_second) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortSecondWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_second_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the time zone name field using compiled data.
         *
         * See the [Rust documentation for `try_new_short_time_zone_name`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_time_zone_name) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortTimeZoneName(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for the time zone name field using a data provider.
         *
         * See the [Rust documentation for `try_new_short_time_zone_name`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_time_zone_name) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun shortTimeZoneNameWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the era field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow_era`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_era) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowEra(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_era_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the era field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow_era`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_era) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowEraWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_era_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the year field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_year) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowYear(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_year_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the year field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_year) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowYearWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_year_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the quarter field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow_quarter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_quarter) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowQuarter(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_quarter_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the quarter field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow_quarter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_quarter) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowQuarterWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_quarter_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the month field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow_month`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_month) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowMonth(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_month_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the month field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow_month`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_month) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowMonthWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_month_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the week of year field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow_week_of_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_week_of_year) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowWeekOfYear(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the week of year field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow_week_of_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_week_of_year) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowWeekOfYearWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the weekday field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow_weekday`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_weekday) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowWeekday(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_weekday_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the weekday field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow_weekday`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_weekday) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowWeekdayWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_weekday_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the day field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow_day`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_day) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowDay(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_day_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the day field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow_day`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_day) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowDayWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_day_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the day period field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow_day_period`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_day_period) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowDayPeriod(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_day_period_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the day period field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow_day_period`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_day_period) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowDayPeriodWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_day_period_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the hour field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow_hour`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_hour) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowHour(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_hour_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the hour field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow_hour`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_hour) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowHourWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_hour_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the minute field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow_minute`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_minute) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowMinute(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_minute_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the minute field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow_minute`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_minute) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowMinuteWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_minute_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the second field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow_second`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_second) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowSecond(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_second_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the second field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow_second`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_second) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowSecondWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_second_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the time zone name field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow_time_zone_name`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_time_zone_name) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowTimeZoneName(locale: Locale): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_mv1(locale.handle, write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for the time zone name field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow_time_zone_name`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_time_zone_name) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun narrowTimeZoneNameWithProvider(provider: DataProvider, locale: Locale): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_with_provider_mv1(provider.handle, locale.handle, write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
    }

}