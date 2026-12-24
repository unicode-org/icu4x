package org.unicode.icu4x;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface DateTimeFieldNamesUnstableLib: Library {
    fun icu4x_DateTimeFieldNamesUnstable_destroy_mv1(handle: Pointer)
    fun icu4x_DateTimeFieldNamesUnstable_for_field_long_mv1(locale: Pointer, field: Int, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_for_field_long_with_provider_mv1(provider: Pointer, locale: Pointer, field: Int, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_for_field_short_mv1(locale: Pointer, field: Int, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_for_field_short_with_provider_mv1(provider: Pointer, locale: Pointer, field: Int, write: Pointer): ResultUnitInt
    fun icu4x_DateTimeFieldNamesUnstable_for_field_narrow_mv1(locale: Pointer, field: Int, write: Pointer): OptionUnit
    fun icu4x_DateTimeFieldNamesUnstable_for_field_narrow_with_provider_mv1(provider: Pointer, locale: Pointer, field: Int, write: Pointer): ResultUnitInt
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
         * Looks up the long localized display name for a date/time field using compiled data.
         *
         * See the [Rust documentation for `try_new_long`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forFieldLong(locale: Locale, field: DateTimeFieldUnstable): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_for_field_long_mv1(locale.handle, field.toNative(), write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the long localized display name for a date/time field using a data provider.
         *
         * See the [Rust documentation for `try_new_long`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forFieldLongWithProvider(provider: DataProvider, locale: Locale, field: DateTimeFieldUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_for_field_long_with_provider_mv1(provider.handle, locale.handle, field.toNative(), write);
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
         * Looks up the short localized display name for a date/time field using compiled data.
         *
         * See the [Rust documentation for `try_new_short`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forFieldShort(locale: Locale, field: DateTimeFieldUnstable): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_for_field_short_mv1(locale.handle, field.toNative(), write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the short localized display name for a date/time field using a data provider.
         *
         * See the [Rust documentation for `try_new_short`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forFieldShortWithProvider(provider: DataProvider, locale: Locale, field: DateTimeFieldUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_for_field_short_with_provider_mv1(provider.handle, locale.handle, field.toNative(), write);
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
         * Looks up the narrow localized display name for a date/time field using compiled data.
         *
         * See the [Rust documentation for `try_new_narrow`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forFieldNarrow(locale: Locale, field: DateTimeFieldUnstable): String? {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_for_field_narrow_mv1(locale.handle, field.toNative(), write);
            
            returnVal.option() ?: return null

            val returnString = DW.writeToString(write)
            return returnString
                                    
        }
        @JvmStatic
        
        /**
         * Looks up the narrow localized display name for a date/time field using a data provider.
         *
         * See the [Rust documentation for `try_new_narrow`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forFieldNarrowWithProvider(provider: DataProvider, locale: Locale, field: DateTimeFieldUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_DateTimeFieldNamesUnstable_for_field_narrow_with_provider_mv1(provider.handle, locale.handle, field.toNative(), write);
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