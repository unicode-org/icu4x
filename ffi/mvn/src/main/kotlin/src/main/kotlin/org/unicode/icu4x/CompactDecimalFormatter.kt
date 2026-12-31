package org.unicode.icu4x;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface CompactDecimalFormatterLib: Library {
    fun icu4x_CompactDecimalFormatter_destroy_mv1(handle: Pointer)
    fun icu4x_CompactDecimalFormatter_create_short_v1_mv1(locale: Pointer, options: CompactDecimalFormatterOptionsNative): ResultPointerInt
    fun icu4x_CompactDecimalFormatter_create_short_v1_with_provider_mv1(provider: Pointer, locale: Pointer, options: CompactDecimalFormatterOptionsNative): ResultPointerInt
    fun icu4x_CompactDecimalFormatter_create_long_v1_mv1(locale: Pointer, options: CompactDecimalFormatterOptionsNative): ResultPointerInt
    fun icu4x_CompactDecimalFormatter_create_long_v1_with_provider_mv1(provider: Pointer, locale: Pointer, options: CompactDecimalFormatterOptionsNative): ResultPointerInt
    fun icu4x_CompactDecimalFormatter_format_mv1(handle: Pointer, value: Pointer, write: Pointer): Unit
    fun icu4x_CompactDecimalFormatter_format_to_parts_utf16_mv1(handle: Pointer, value: Pointer, parts: Pointer, write: Pointer): Unit
    fun icu4x_CompactDecimalFormatter_format_with_exponent_mv1(handle: Pointer, significand: Pointer, exponent: FFIUint8, write: Pointer): ResultUnitCompactExponentErrorNative
    fun icu4x_CompactDecimalFormatter_format_with_exponent_to_parts_utf16_mv1(handle: Pointer, significand: Pointer, exponent: FFIUint8, parts: Pointer, write: Pointer): ResultUnitCompactExponentErrorNative
    fun icu4x_CompactDecimalFormatter_compact_exponent_for_magnitude_mv1(handle: Pointer, magnitude: Short): FFIUint8
}
/**
 * An ICU4X `CompactDecimalFormatter` object capable of formatting a [Decimal] as a
 * locale-sensitive compact number string (e.g. `1.2K` or `1.2 thousand`).
 *
 * See the [Rust documentation for `CompactDecimalFormatter`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CompactDecimalFormatter internal constructor (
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

    private class CompactDecimalFormatterCleaner(val handle: Pointer, val lib: CompactDecimalFormatterLib) : Runnable {
        override fun run() {
            lib.icu4x_CompactDecimalFormatter_destroy_mv1(handle)
        }
    }
    private fun registerCleaner() {
        CLEANER.register(this, CompactDecimalFormatter.CompactDecimalFormatterCleaner(handle, CompactDecimalFormatter.lib));
    }

    companion object {
        internal val libClass: Class<CompactDecimalFormatterLib> = CompactDecimalFormatterLib::class.java
        internal val lib: CompactDecimalFormatterLib = Native.load("icu4x", libClass)
        @JvmStatic
        
        /**
         * Creates a new short [CompactDecimalFormatter] from compiled locale data and an options bag.
         *
         * See the [Rust documentation for `try_new_short`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.try_new_short) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_short(locale: Locale, options: CompactDecimalFormatterOptions): Result<CompactDecimalFormatter> {
            
            val returnVal = lib.icu4x_CompactDecimalFormatter_create_short_v1_mv1(locale.handle, options.toNative());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = CompactDecimalFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new short [CompactDecimalFormatter] using a particular data source.
         *
         * See the [Rust documentation for `try_new_short`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.try_new_short) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_short_with_provider(provider: DataProvider, locale: Locale, options: CompactDecimalFormatterOptions): Result<CompactDecimalFormatter> {
            
            val returnVal = lib.icu4x_CompactDecimalFormatter_create_short_v1_with_provider_mv1(provider.handle, locale.handle, options.toNative());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = CompactDecimalFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new long [CompactDecimalFormatter] from compiled locale data and an options bag.
         *
         * See the [Rust documentation for `try_new_long`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.try_new_long) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_long(locale: Locale, options: CompactDecimalFormatterOptions): Result<CompactDecimalFormatter> {
            
            val returnVal = lib.icu4x_CompactDecimalFormatter_create_long_v1_mv1(locale.handle, options.toNative());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = CompactDecimalFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new long [CompactDecimalFormatter] using a particular data source.
         *
         * See the [Rust documentation for `try_new_long`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.try_new_long) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_long_with_provider(provider: DataProvider, locale: Locale, options: CompactDecimalFormatterOptions): Result<CompactDecimalFormatter> {
            
            val returnVal = lib.icu4x_CompactDecimalFormatter_create_long_v1_with_provider_mv1(provider.handle, locale.handle, options.toNative());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = CompactDecimalFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
    }
    
    /**
     * Formats a [Decimal] by automatically scaling and rounding it.
     *
     * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.format) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun format(value: Decimal): String {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_CompactDecimalFormatter_format_mv1(handle, value.handle, write);
        
        val returnString = DW.writeToString(write)
        return returnString
    }
    
    /**
     * Formats a [Decimal] by automatically scaling and rounding it as UTF-16, recording part spans into [Parts].
     *
     * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.format) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun formatToParts(value: Decimal, parts: Parts): String {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_CompactDecimalFormatter_format_to_parts_utf16_mv1(handle, value.handle, parts.handle /* note this is a mutable reference. Think carefully about using, especially concurrently */, write);
        
        val returnString = DW.writeToString16(write)
        return returnString
    }
    
    /**
     * Formats a pre-scaled [Decimal] significand together with its compact `exponent`
     * using the locale's compact pattern for that magnitude.
     *
     * `exponent` must match the value returned by [Self::compact_exponent_for_magnitude]
     * for the unscaled number's base-10 magnitude; otherwise this returns
     * [CompactExponentError].
     *
     * See the [Rust documentation for `format_with_exponent`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.format_with_exponent) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun formatWithExponent(significand: Decimal, exponent: UByte): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_CompactDecimalFormatter_format_with_exponent_mv1(handle, significand.handle, FFIUint8(exponent), write);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            
            val returnString = DW.writeToString(write)
            return returnString.ok()
        } else {
            return CompactExponentError().err()
        }
    }
    
    /**
     * Formats a pre-scaled [Decimal] significand together with its compact `exponent`
     * as UTF-16, recording part spans into [Parts].
     *
     * `exponent` must match the value returned by [Self::compact_exponent_for_magnitude]
     * for the unscaled number's base-10 magnitude; otherwise this returns
     * [CompactExponentError].
     *
     * See the [Rust documentation for `format_with_exponent`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.format_with_exponent) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun formatWithExponentToParts(significand: Decimal, exponent: UByte, parts: Parts): Result<String> {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_CompactDecimalFormatter_format_with_exponent_to_parts_utf16_mv1(handle, significand.handle, FFIUint8(exponent), parts.handle /* note this is a mutable reference. Think carefully about using, especially concurrently */, write);
        val nativeOkVal = returnVal.getNativeOk();
        if (nativeOkVal != null) {
            
            val returnString = DW.writeToString16(write)
            return returnString.ok()
        } else {
            return CompactExponentError().err()
        }
    }
    
    /**
     * Returns the compact decimal exponent that should be used for a number of
     * the given magnitude when using this formatter.
     *
     * See the [Rust documentation for `compact_exponent_for_magnitude`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.compact_exponent_for_magnitude) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun compactExponentForMagnitude(magnitude: Short): UByte {
        
        val returnVal = lib.icu4x_CompactDecimalFormatter_compact_exponent_for_magnitude_mv1(handle, magnitude);
        return (returnVal.toUByte())
    }

}