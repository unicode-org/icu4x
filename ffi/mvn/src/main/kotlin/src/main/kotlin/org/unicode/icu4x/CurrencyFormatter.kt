package org.unicode.icu4x;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface CurrencyFormatterLib: Library {
    fun icu4x_CurrencyFormatter_destroy_mv1(handle: Pointer)
    fun icu4x_CurrencyFormatter_create_symbol_v1_mv1(locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_symbol_v1_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_symbol_narrow_v1_mv1(locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_symbol_narrow_v1_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_code_v1_mv1(locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_code_v1_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_name_mv1(locale: Pointer, currencyCode: Slice): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_name_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_no_currency_v1_mv1(locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_no_currency_v1_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_symbol_v1_mv1(locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_symbol_v1_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_mv1(locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_code_v1_mv1(locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_code_v1_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_name_mv1(locale: Pointer, currencyCode: Slice): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_name_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_long_symbol_v1_mv1(locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_long_symbol_v1_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_mv1(locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_long_code_v1_mv1(locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_long_code_v1_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice, options: CurrencyFormatterOptionsNative): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_long_name_mv1(locale: Pointer, currencyCode: Slice): ResultPointerInt
    fun icu4x_CurrencyFormatter_create_compact_long_name_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice): ResultPointerInt
    fun icu4x_CurrencyFormatter_format_mv1(handle: Pointer, value: Pointer, write: Pointer): Unit
}
/**
 * An ICU4X `CurrencyFormatter` object capable of formatting a [Decimal] as a
 * locale-sensitive monetary amount (either standard decimal or compact).
 *
 * See the [Rust documentation for `CurrencyFormatter`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CurrencyFormatter internal constructor (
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

    private class CurrencyFormatterCleaner(val handle: Pointer, val lib: CurrencyFormatterLib) : Runnable {
        override fun run() {
            lib.icu4x_CurrencyFormatter_destroy_mv1(handle)
        }
    }
    private fun registerCleaner() {
        CLEANER.register(this, CurrencyFormatter.CurrencyFormatterCleaner(handle, CurrencyFormatter.lib));
    }

    companion object {
        internal val libClass: Class<CurrencyFormatterLib> = CurrencyFormatterLib::class.java
        internal val lib: CurrencyFormatterLib = Native.load("icu4x", libClass)
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for standard decimal formatting with short currency symbols from compiled locale data.
         *
         * See the [Rust documentation for `try_new_symbol`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_symbol) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_symbol(locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_symbol_v1_mv1(locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for standard decimal formatting with short currency symbols using a particular data source.
         *
         * See the [Rust documentation for `try_new_symbol`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_symbol) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_symbol_with_provider(provider: DataProvider, locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_symbol_v1_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for standard decimal formatting with narrow currency symbols from compiled locale data.
         *
         * See the [Rust documentation for `try_new_symbol_narrow`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_symbol_narrow) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_symbol_narrow(locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_symbol_narrow_v1_mv1(locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for standard decimal formatting with narrow currency symbols using a particular data source.
         *
         * See the [Rust documentation for `try_new_symbol_narrow`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_symbol_narrow) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_symbol_narrow_with_provider(provider: DataProvider, locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_symbol_narrow_v1_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for standard decimal formatting using the 3-letter ISO currency code from compiled locale data.
         *
         * See the [Rust documentation for `try_new_code`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_code) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_code(locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_code_v1_mv1(locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for standard decimal formatting using the 3-letter ISO currency code using a particular data source.
         *
         * See the [Rust documentation for `try_new_code`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_code) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_code_with_provider(provider: DataProvider, locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_code_v1_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for standard decimal formatting with full currency display names from compiled locale data.
         *
         * See the [Rust documentation for `try_new_name`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_name) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createName(locale: Locale, currencyCode: String): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_name_mv1(locale.handle, currencyCodeSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for standard decimal formatting with full currency display names using a particular data source.
         *
         * See the [Rust documentation for `try_new_name`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_name) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createNameWithProvider(provider: DataProvider, locale: Locale, currencyCode: String): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_name_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for standard decimal formatting without a currency symbol, code, or name from compiled locale data.
         *
         * See the [Rust documentation for `try_new_no_currency`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_no_currency) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_no_currency(locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_no_currency_v1_mv1(locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for standard decimal formatting without a currency symbol, code, or name using a particular data source.
         *
         * See the [Rust documentation for `try_new_no_currency`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_no_currency) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_no_currency_with_provider(provider: DataProvider, locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_no_currency_v1_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact short formatting with short currency symbols from compiled locale data.
         *
         * See the [Rust documentation for `try_new_compact_symbol`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_symbol) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_compact_symbol(locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_symbol_v1_mv1(locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact short formatting with short currency symbols using a particular data source.
         *
         * See the [Rust documentation for `try_new_compact_symbol`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_symbol) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_compact_symbol_with_provider(provider: DataProvider, locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_symbol_v1_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact short formatting with narrow currency symbols from compiled locale data.
         *
         * See the [Rust documentation for `try_new_compact_symbol_narrow`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_symbol_narrow) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_compact_symbol_narrow(locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_mv1(locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact short formatting with narrow currency symbols using a particular data source.
         *
         * See the [Rust documentation for `try_new_compact_symbol_narrow`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_symbol_narrow) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_compact_symbol_narrow_with_provider(provider: DataProvider, locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact short formatting using the 3-letter ISO currency code from compiled locale data.
         *
         * See the [Rust documentation for `try_new_compact_code`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_code) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_compact_code(locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_code_v1_mv1(locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact short formatting using the 3-letter ISO currency code using a particular data source.
         *
         * See the [Rust documentation for `try_new_compact_code`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_code) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_compact_code_with_provider(provider: DataProvider, locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_code_v1_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact short formatting with full currency display names from compiled locale data.
         *
         * See the [Rust documentation for `try_new_compact_name`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_name) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createCompactName(locale: Locale, currencyCode: String): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_name_mv1(locale.handle, currencyCodeSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact short formatting with full currency display names using a particular data source.
         *
         * See the [Rust documentation for `try_new_compact_name`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_name) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createCompactNameWithProvider(provider: DataProvider, locale: Locale, currencyCode: String): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_name_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact long formatting with short currency symbols from compiled locale data.
         *
         * See the [Rust documentation for `try_new_compact_long_symbol`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_symbol) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_compact_long_symbol(locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_long_symbol_v1_mv1(locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact long formatting with short currency symbols using a particular data source.
         *
         * See the [Rust documentation for `try_new_compact_long_symbol`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_symbol) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_compact_long_symbol_with_provider(provider: DataProvider, locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_long_symbol_v1_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact long formatting with narrow currency symbols from compiled locale data.
         *
         * See the [Rust documentation for `try_new_compact_long_symbol_narrow`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_symbol_narrow) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_compact_long_symbol_narrow(locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_mv1(locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact long formatting with narrow currency symbols using a particular data source.
         *
         * See the [Rust documentation for `try_new_compact_long_symbol_narrow`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_symbol_narrow) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_compact_long_symbol_narrow_with_provider(provider: DataProvider, locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact long formatting using the 3-letter ISO currency code from compiled locale data.
         *
         * See the [Rust documentation for `try_new_compact_long_code`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_code) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_compact_long_code(locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_long_code_v1_mv1(locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact long formatting using the 3-letter ISO currency code using a particular data source.
         *
         * See the [Rust documentation for `try_new_compact_long_code`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_code) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_compact_long_code_with_provider(provider: DataProvider, locale: Locale, currencyCode: String, options: CurrencyFormatterOptions): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_long_code_v1_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice, options.toNative());
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact long formatting with full currency display names from compiled locale data.
         *
         * See the [Rust documentation for `try_new_compact_long_name`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_name) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createCompactLongName(locale: Locale, currencyCode: String): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_long_name_mv1(locale.handle, currencyCodeSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [CurrencyFormatter] for compact long formatting with full currency display names using a particular data source.
         *
         * See the [Rust documentation for `try_new_compact_long_name`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_name) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun createCompactLongNameWithProvider(provider: DataProvider, locale: Locale, currencyCode: String): Result<CurrencyFormatter> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            
            val returnVal = lib.icu4x_CurrencyFormatter_create_compact_long_name_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val selfEdges: List<Any> = listOf()
                    val handle = nativeOkVal 
                    val returnOpaque = CurrencyFormatter(handle, selfEdges, true)
                    return returnOpaque.ok()
                } else {
                    return CurrencyFormatterErrorError(CurrencyFormatterError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
    }
    
    /**
     * Formats a [Decimal] monetary amount to a string.
     *
     * See the [Rust documentation for `format_fixed_decimal`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.format_fixed_decimal) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun format(value: Decimal): String {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_CurrencyFormatter_format_mv1(handle, value.handle, write);
        
        val returnString = DW.writeToString(write)
        return returnString
    }

}