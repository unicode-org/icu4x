package org.unicode.icu4x;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface ZonedDateTimeFormatterGregorianLib: Library {
    fun icu4x_ZonedDateTimeFormatterGregorian_destroy_mv1(handle: Pointer)
    fun icu4x_ZonedDateTimeFormatterGregorian_create_from_skeleton_mv1(locale: Pointer, skeleton: Slice): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_from_skeleton_with_provider_mv1(provider: Pointer, locale: Pointer, skeleton: Slice): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_specific_long_mv1(locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_specific_long_with_provider_mv1(provider: Pointer, locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_specific_short_mv1(locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_specific_short_with_provider_mv1(provider: Pointer, locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_localized_offset_long_mv1(locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_localized_offset_long_with_provider_mv1(provider: Pointer, locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_localized_offset_short_mv1(locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_localized_offset_short_with_provider_mv1(provider: Pointer, locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_generic_long_mv1(locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_generic_long_with_provider_mv1(provider: Pointer, locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_generic_short_mv1(locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_generic_short_with_provider_mv1(provider: Pointer, locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_location_mv1(locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_location_with_provider_mv1(provider: Pointer, locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_exemplar_city_mv1(locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_create_exemplar_city_with_provider_mv1(provider: Pointer, locale: Pointer, formatter: Pointer): ResultPointerInt
    fun icu4x_ZonedDateTimeFormatterGregorian_format_iso_mv1(handle: Pointer, isoDate: Pointer, time: Pointer, zone: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_ZonedDateTimeFormatterGregorian_format_iso_to_parts_utf16_mv1(handle: Pointer, isoDate: Pointer, time: Pointer, zone: Pointer, parts: Pointer, write: Pointer): ResultUnitInt
    fun icu4x_ZonedDateTimeFormatterGregorian_format_same_calendar_mv1(handle: Pointer, date: Pointer, time: Pointer, zone: Pointer, write: Pointer): ResultUnitDateTimeMismatchedCalendarErrorNative
    fun icu4x_ZonedDateTimeFormatterGregorian_format_same_calendar_to_parts_utf16_mv1(handle: Pointer, date: Pointer, time: Pointer, zone: Pointer, parts: Pointer, write: Pointer): ResultUnitDateTimeMismatchedCalendarErrorNative
}
/**
 * See the [Rust documentation for `FixedCalendarDateTimeFormatter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.FixedCalendarDateTimeFormatter.html) for more information.
 */
class ZonedDateTimeFormatterGregorian internal constructor (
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

    private class ZonedDateTimeFormatterGregorianCleaner(val handle: Pointer, val lib: ZonedDateTimeFormatterGregorianLib) : Runnable {
        override fun run() {
            lib.icu4x_ZonedDateTimeFormatterGregorian_destroy_mv1(handle)
        }
    }
    private fun registerCleaner() {
        CLEANER.register(this, ZonedDateTimeFormatterGregorian.ZonedDateTimeFormatterGregorianCleaner(handle, ZonedDateTimeFormatterGregorian.lib));
    }

    companion object {
        internal val libClass: Class<ZonedDateTimeFormatterGregorianLib> = ZonedDateTimeFormatterGregorianLib::class.java
        internal val lib: ZonedDateTimeFormatterGregorianLib = Native.load("icu4x", libClass)
        @JvmStatic
        
        /**
         * Creates a zoned formatter from a UTS #35 skeleton string.
         *
         * See the [Rust documentation for `from_skeleton`](https://docs.rs/icu/2.4.0/icu/datetime/fieldbag/struct.DateTimeFieldBag.html#method.from_skeleton) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createFromSkeleton(locale: Locale, skeleton: String): Result<ZonedDateTimeFormatterGregorian> {
            val skeletonSliceMemory = PrimitiveArrayTools.borrowUtf8(skeleton)
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_from_skeleton_mv1(locale.handle, skeletonSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                skeletonSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter from a UTS #35 skeleton string.
         *
         * See the [Rust documentation for `from_skeleton`](https://docs.rs/icu/2.4.0/icu/datetime/fieldbag/struct.DateTimeFieldBag.html#method.from_skeleton) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createFromSkeletonWithProvider(provider: DataProvider, locale: Locale, skeleton: String): Result<ZonedDateTimeFormatterGregorian> {
            val skeletonSliceMemory = PrimitiveArrayTools.borrowUtf8(skeleton)
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_from_skeleton_with_provider_mv1(provider.handle, locale.handle, skeletonSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                skeletonSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `SpecificLong`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.SpecificLong.html) for more information.
         */
        fun createSpecificLong(locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_specific_long_mv1(locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `SpecificLong`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.SpecificLong.html) for more information.
         */
        fun createSpecificLongWithProvider(provider: DataProvider, locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_specific_long_with_provider_mv1(provider.handle, locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `SpecificShort`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.SpecificShort.html) for more information.
         */
        fun createSpecificShort(locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_specific_short_mv1(locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `SpecificShort`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.SpecificShort.html) for more information.
         */
        fun createSpecificShortWithProvider(provider: DataProvider, locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_specific_short_with_provider_mv1(provider.handle, locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `LocalizedOffsetLong`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.LocalizedOffsetLong.html) for more information.
         */
        fun createLocalizedOffsetLong(locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_localized_offset_long_mv1(locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `LocalizedOffsetLong`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.LocalizedOffsetLong.html) for more information.
         */
        fun createLocalizedOffsetLongWithProvider(provider: DataProvider, locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_localized_offset_long_with_provider_mv1(provider.handle, locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `LocalizedOffsetShort`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.LocalizedOffsetShort.html) for more information.
         */
        fun createLocalizedOffsetShort(locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_localized_offset_short_mv1(locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `LocalizedOffsetShort`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.LocalizedOffsetShort.html) for more information.
         */
        fun createLocalizedOffsetShortWithProvider(provider: DataProvider, locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_localized_offset_short_with_provider_mv1(provider.handle, locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `GenericLong`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.GenericLong.html) for more information.
         */
        fun createGenericLong(locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_generic_long_mv1(locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `GenericLong`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.GenericLong.html) for more information.
         */
        fun createGenericLongWithProvider(provider: DataProvider, locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_generic_long_with_provider_mv1(provider.handle, locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `GenericShort`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.GenericShort.html) for more information.
         */
        fun createGenericShort(locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_generic_short_mv1(locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `GenericShort`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.GenericShort.html) for more information.
         */
        fun createGenericShortWithProvider(provider: DataProvider, locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_generic_short_with_provider_mv1(provider.handle, locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `Location`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.Location.html) for more information.
         */
        fun createLocation(locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_location_mv1(locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `Location`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.Location.html) for more information.
         */
        fun createLocationWithProvider(provider: DataProvider, locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_location_with_provider_mv1(provider.handle, locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `ExemplarCity`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.ExemplarCity.html) for more information.
         */
        fun createExemplarCity(locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_exemplar_city_mv1(locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a zoned formatter based on a non-zoned formatter.
         *
         * Caution: The locale provided here must match the locale used to construct the non-zoned formatter,
         * or else unexpected behavior may occur!
         *
         * See the [Rust documentation for `ExemplarCity`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/zone/struct.ExemplarCity.html) for more information.
         */
        fun createExemplarCityWithProvider(provider: DataProvider, locale: Locale, formatter: DateTimeFormatterGregorian): Result<ZonedDateTimeFormatterGregorian> {
            
            val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_create_exemplar_city_with_provider_mv1(provider.handle, locale.handle, formatter.handle);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = ZonedDateTimeFormatterGregorian(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
    }
    
    /**
     * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/datetime/struct.FixedCalendarDateTimeFormatter.html#method.format) for more information.
     */
    fun formatIso(isoDate: IsoDate, time: Time, zone: TimeZoneInfo): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_format_iso_mv1(handle, isoDate.handle, time.handle, zone.handle, write);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            
            val returnString = DW.writeToString(write)
            return returnString.ok()
        } else {
            return DateTimeWriteErrorError(DateTimeWriteError.fromNative(returnVal.getNativeErr()!!)).err()
        }
    }
    
    /**
     * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/datetime/struct.FixedCalendarDateTimeFormatter.html#method.format) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun formatIsoToParts(isoDate: IsoDate, time: Time, zone: TimeZoneInfo, parts: Parts): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_format_iso_to_parts_utf16_mv1(handle, isoDate.handle, time.handle, zone.handle, parts.handle /* note this is a mutable reference. Think carefully about using, especially concurrently */, write);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            
            val returnString = DW.writeToString16(write)
            return returnString.ok()
        } else {
            return DateTimeWriteErrorError(DateTimeWriteError.fromNative(returnVal.getNativeErr()!!)).err()
        }
    }
    
    /**
     * See the [Rust documentation for `format_same_calendar`](https://docs.rs/icu/2.4.0/icu/datetime/struct.FixedCalendarDateTimeFormatter.html#method.format_same_calendar) for more information.
     */
    fun formatSameCalendar(date: Date, time: Time, zone: TimeZoneInfo): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_format_same_calendar_mv1(handle, date.handle, time.handle, zone.handle, write);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            
            val returnString = DW.writeToString(write)
            return returnString.ok()
        } else {
            val returnStruct = DateTimeMismatchedCalendarError.fromNative(returnVal.getNativeErr()!!)
            return returnStruct.err()
        }
    }
    
    /**
     * See the [Rust documentation for `format_same_calendar`](https://docs.rs/icu/2.4.0/icu/datetime/struct.FixedCalendarDateTimeFormatter.html#method.format_same_calendar) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun formatSameCalendarToParts(date: Date, time: Time, zone: TimeZoneInfo, parts: Parts): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_ZonedDateTimeFormatterGregorian_format_same_calendar_to_parts_utf16_mv1(handle, date.handle, time.handle, zone.handle, parts.handle /* note this is a mutable reference. Think carefully about using, especially concurrently */, write);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            
            val returnString = DW.writeToString16(write)
            return returnString.ok()
        } else {
            val returnStruct = DateTimeMismatchedCalendarError.fromNative(returnVal.getNativeErr()!!)
            return returnStruct.err()
        }
    }

}