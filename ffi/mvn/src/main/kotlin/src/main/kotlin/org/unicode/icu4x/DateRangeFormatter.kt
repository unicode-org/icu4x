package org.unicode.icu4x;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface DateRangeFormatterLib: Library {
    fun icu4x_DateRangeFormatter_destroy_mv1(handle: Pointer)
    fun icu4x_DateRangeFormatter_create_d_mv1(locale: Pointer, length: OptionInt, alignment: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_d_with_provider_mv1(provider: Pointer, locale: Pointer, length: OptionInt, alignment: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_md_mv1(locale: Pointer, length: OptionInt, alignment: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_md_with_provider_mv1(provider: Pointer, locale: Pointer, length: OptionInt, alignment: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_ymd_mv1(locale: Pointer, length: OptionInt, alignment: OptionInt, yearStyle: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_ymd_with_provider_mv1(provider: Pointer, locale: Pointer, length: OptionInt, alignment: OptionInt, yearStyle: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_de_mv1(locale: Pointer, length: OptionInt, alignment: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_de_with_provider_mv1(provider: Pointer, locale: Pointer, length: OptionInt, alignment: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_mde_mv1(locale: Pointer, length: OptionInt, alignment: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_mde_with_provider_mv1(provider: Pointer, locale: Pointer, length: OptionInt, alignment: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_ymde_mv1(locale: Pointer, length: OptionInt, alignment: OptionInt, yearStyle: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_ymde_with_provider_mv1(provider: Pointer, locale: Pointer, length: OptionInt, alignment: OptionInt, yearStyle: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_e_mv1(locale: Pointer, length: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_e_with_provider_mv1(provider: Pointer, locale: Pointer, length: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_m_mv1(locale: Pointer, length: OptionInt, alignment: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_m_with_provider_mv1(provider: Pointer, locale: Pointer, length: OptionInt, alignment: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_ym_mv1(locale: Pointer, length: OptionInt, alignment: OptionInt, yearStyle: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_ym_with_provider_mv1(provider: Pointer, locale: Pointer, length: OptionInt, alignment: OptionInt, yearStyle: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_y_mv1(locale: Pointer, length: OptionInt, alignment: OptionInt, yearStyle: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_create_y_with_provider_mv1(provider: Pointer, locale: Pointer, length: OptionInt, alignment: OptionInt, yearStyle: OptionInt): ResultPointerInt
    fun icu4x_DateRangeFormatter_format_iso_mv1(handle: Pointer, startIsoDate: Pointer, endIsoDate: Pointer, write: Pointer): Unit
    fun icu4x_DateRangeFormatter_format_iso_to_parts_utf16_mv1(handle: Pointer, startIsoDate: Pointer, endIsoDate: Pointer, parts: Pointer, write: Pointer): Unit
    fun icu4x_DateRangeFormatter_format_same_calendar_mv1(handle: Pointer, startDate: Pointer, endDate: Pointer, write: Pointer): Unit
    fun icu4x_DateRangeFormatter_format_same_calendar_to_parts_utf16_mv1(handle: Pointer, startDate: Pointer, endDate: Pointer, parts: Pointer, write: Pointer): Unit
}
/**
 * See the [Rust documentation for `DateRangeFormatter`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class DateRangeFormatter internal constructor (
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

    private class DateRangeFormatterCleaner(val handle: Pointer, val lib: DateRangeFormatterLib) : Runnable {
        override fun run() {
            lib.icu4x_DateRangeFormatter_destroy_mv1(handle)
        }
    }
    private fun registerCleaner() {
        CLEANER.register(this, DateRangeFormatter.DateRangeFormatterCleaner(handle, DateRangeFormatter.lib));
    }

    companion object {
        internal val libClass: Class<DateRangeFormatterLib> = DateRangeFormatterLib::class.java
        internal val lib: DateRangeFormatterLib = Native.load("icu4x", libClass)
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `D`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.D.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.D.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.D.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createD(locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_d_mv1(locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `D`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.D.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.D.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.D.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createDWithProvider(provider: DataProvider, locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_d_with_provider_mv1(provider.handle, locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `MD`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.MD.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.MD.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.MD.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createMd(locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_md_mv1(locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `MD`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.MD.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.MD.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.MD.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createMdWithProvider(provider: DataProvider, locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_md_with_provider_mv1(provider.handle, locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `YMD`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMD.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMD.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMD.html#method.with_year_style), [3](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMD.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createYmd(locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?, yearStyle: YearStyle?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_ymd_mv1(locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), yearStyle?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `YMD`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMD.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMD.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMD.html#method.with_year_style), [3](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMD.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createYmdWithProvider(provider: DataProvider, locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?, yearStyle: YearStyle?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_ymd_with_provider_mv1(provider.handle, locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), yearStyle?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `DE`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.DE.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.DE.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.DE.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createDe(locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_de_mv1(locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `DE`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.DE.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.DE.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.DE.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createDeWithProvider(provider: DataProvider, locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_de_with_provider_mv1(provider.handle, locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `MDE`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.MDE.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.MDE.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.MDE.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createMde(locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_mde_mv1(locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `MDE`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.MDE.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.MDE.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.MDE.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createMdeWithProvider(provider: DataProvider, locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_mde_with_provider_mv1(provider.handle, locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `YMDE`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMDE.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMDE.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMDE.html#method.with_year_style), [3](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMDE.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createYmde(locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?, yearStyle: YearStyle?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_ymde_mv1(locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), yearStyle?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `YMDE`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMDE.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMDE.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMDE.html#method.with_year_style), [3](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YMDE.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createYmdeWithProvider(provider: DataProvider, locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?, yearStyle: YearStyle?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_ymde_with_provider_mv1(provider.handle, locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), yearStyle?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `E`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.E.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.E.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createE(locale: Locale, length: DateTimeLength?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_e_mv1(locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `E`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.E.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.E.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createEWithProvider(provider: DataProvider, locale: Locale, length: DateTimeLength?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_e_with_provider_mv1(provider.handle, locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `M`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.M.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.M.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.M.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createM(locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_m_mv1(locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `M`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.M.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.M.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.M.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createMWithProvider(provider: DataProvider, locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_m_with_provider_mv1(provider.handle, locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `YM`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YM.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YM.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YM.html#method.with_year_style), [3](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YM.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createYm(locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?, yearStyle: YearStyle?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_ym_mv1(locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), yearStyle?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `YM`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YM.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YM.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YM.html#method.with_year_style), [3](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.YM.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createYmWithProvider(provider: DataProvider, locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?, yearStyle: YearStyle?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_ym_with_provider_mv1(provider.handle, locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), yearStyle?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `Y`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.Y.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.Y.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.Y.html#method.with_year_style), [3](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.Y.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createY(locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?, yearStyle: YearStyle?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_y_mv1(locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), yearStyle?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.try_new) for more information.
         *
         * See the [Rust documentation for `Y`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.Y.html) for more information.
         *
         * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.Y.html#method.with_alignment), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.Y.html#method.with_year_style), [3](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.Y.html#method.for_length)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createYWithProvider(provider: DataProvider, locale: Locale, length: DateTimeLength?, alignment: DateTimeAlignment?, yearStyle: YearStyle?): Result<DateRangeFormatter> {
            
            val returnVal = lib.icu4x_DateRangeFormatter_create_y_with_provider_mv1(provider.handle, locale.handle, length?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), alignment?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none(), yearStyle?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = DateRangeFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DateTimeFormatterLoadErrorError(DateTimeFormatterLoadError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
    }
    
    /**
     * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.format) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun formatIso(startIsoDate: IsoDate, endIsoDate: IsoDate): String {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_DateRangeFormatter_format_iso_mv1(handle, startIsoDate.handle, endIsoDate.handle, write);
        
        val returnString = DW.writeToString(write)
        return returnString
    }
    
    /**
     * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.format) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun formatIsoToParts(startIsoDate: IsoDate, endIsoDate: IsoDate, parts: Parts): String {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_DateRangeFormatter_format_iso_to_parts_utf16_mv1(handle, startIsoDate.handle, endIsoDate.handle, parts.handle /* note this is a mutable reference. Think carefully about using, especially concurrently */, write);
        
        val returnString = DW.writeToString16(write)
        return returnString
    }
    
    /**
     * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.format) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun formatSameCalendar(startDate: Date, endDate: Date): String {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_DateRangeFormatter_format_same_calendar_mv1(handle, startDate.handle, endDate.handle, write);
        
        val returnString = DW.writeToString(write)
        return returnString
    }
    
    /**
     * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/datetime/range/struct.DateRangeFormatter.html#method.format) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun formatSameCalendarToParts(startDate: Date, endDate: Date, parts: Parts): String {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_DateRangeFormatter_format_same_calendar_to_parts_utf16_mv1(handle, startDate.handle, endDate.handle, parts.handle /* note this is a mutable reference. Think carefully about using, especially concurrently */, write);
        
        val returnString = DW.writeToString16(write)
        return returnString
    }

}