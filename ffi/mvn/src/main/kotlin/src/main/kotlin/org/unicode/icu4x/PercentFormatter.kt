package org.unicode.icu4x;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface PercentFormatterLib: Library {
    fun icu4x_PercentFormatter_destroy_mv1(handle: Pointer)
    fun icu4x_PercentFormatter_create_v1_mv1(locale: Pointer, options: PercentFormatterOptionsNative): ResultPointerInt
    fun icu4x_PercentFormatter_create_v1_with_provider_mv1(provider: Pointer, locale: Pointer, options: PercentFormatterOptionsNative): ResultPointerInt
    fun icu4x_PercentFormatter_format_mv1(handle: Pointer, value: Pointer, write: Pointer): Unit
    fun icu4x_PercentFormatter_format_to_parts_utf16_mv1(handle: Pointer, value: Pointer, parts: Pointer, write: Pointer): Unit
}
/**
 * An ICU4X `PercentFormatter` object capable of formatting a [Decimal] as a
 * locale-sensitive percentage string.
 *
 * See the [Rust documentation for `PercentFormatter`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/formatter/struct.PercentFormatter.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class PercentFormatter internal constructor (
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

    private class PercentFormatterCleaner(val handle: Pointer, val lib: PercentFormatterLib) : Runnable {
        override fun run() {
            lib.icu4x_PercentFormatter_destroy_mv1(handle)
        }
    }
    private fun registerCleaner() {
        CLEANER.register(this, PercentFormatter.PercentFormatterCleaner(handle, PercentFormatter.lib));
    }

    companion object {
        internal val libClass: Class<PercentFormatterLib> = PercentFormatterLib::class.java
        internal val lib: PercentFormatterLib = Native.load("icu4x", libClass)
        @JvmStatic
        
        /**
         * Creates a new [PercentFormatter] from compiled locale data and an options bag.
         *
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/formatter/struct.PercentFormatter.html#method.try_new) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create(locale: Locale, options: PercentFormatterOptions): Result<PercentFormatter> {
            
            val returnVal = lib.icu4x_PercentFormatter_create_v1_mv1(locale.handle, options.toNative());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = PercentFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Creates a new [PercentFormatter] using a particular data source.
         *
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/formatter/struct.PercentFormatter.html#method.try_new) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun create_with_provider(provider: DataProvider, locale: Locale, options: PercentFormatterOptions): Result<PercentFormatter> {
            
            val returnVal = lib.icu4x_PercentFormatter_create_v1_with_provider_mv1(provider.handle, locale.handle, options.toNative());
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                val selfEdges: List<Any> = listOf()
                val handle = nativeOkVal 
                val returnOpaque = PercentFormatter(handle, selfEdges, true)
                return returnOpaque.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
    }
    
    /**
     * Formats a [Decimal] as a percentage string.
     *
     * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/formatter/struct.PercentFormatter.html#method.format) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun format(value: Decimal): String {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_PercentFormatter_format_mv1(handle, value.handle, write);
        
        val returnString = DW.writeToString(write)
        return returnString
    }
    
    /**
     * Formats a [Decimal] as a UTF-16 percentage string, recording part spans into [Parts].
     *
     * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/formatter/struct.PercentFormatter.html#method.format) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun formatToParts(value: Decimal, parts: Parts): String {
        val write = DW.lib.diplomat_buffer_write_create(0)
        val returnVal = lib.icu4x_PercentFormatter_format_to_parts_utf16_mv1(handle, value.handle, parts.handle /* note this is a mutable reference. Think carefully about using, especially concurrently */, write);
        
        val returnString = DW.writeToString16(write)
        return returnString
    }

}