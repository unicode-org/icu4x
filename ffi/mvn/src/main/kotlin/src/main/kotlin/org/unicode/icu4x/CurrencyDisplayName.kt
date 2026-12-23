package org.unicode.icu4x;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface CurrencyDisplayNameLib: Library {
    fun icu4x_CurrencyDisplayName_destroy_mv1(handle: Pointer)
    fun icu4x_CurrencyDisplayName_for_code_mv1(locale: Pointer, currencyCode: Slice, fallback: Int, write: Pointer): ResultUnitInt
    fun icu4x_CurrencyDisplayName_for_code_with_provider_mv1(provider: Pointer, locale: Pointer, currencyCode: Slice, fallback: Int, write: Pointer): ResultUnitInt
}
/**
 * An ICU4X object for looking up localized currency display names.
 *
 * CLDR provides a single standalone `displayName` per currency (used for ECMA-402
 * `Intl.DisplayNames` `long`, `short`, and `narrow` styles alike; symbols are handled by
 * `CurrencyFormatter`).
 *
 * See the [Rust documentation for `CurrencyDisplayName`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/display_name/struct.CurrencyDisplayName.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CurrencyDisplayName internal constructor (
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

    private class CurrencyDisplayNameCleaner(val handle: Pointer, val lib: CurrencyDisplayNameLib) : Runnable {
        override fun run() {
            lib.icu4x_CurrencyDisplayName_destroy_mv1(handle)
        }
    }
    private fun registerCleaner() {
        CLEANER.register(this, CurrencyDisplayName.CurrencyDisplayNameCleaner(handle, CurrencyDisplayName.lib));
    }

    companion object {
        internal val libClass: Class<CurrencyDisplayNameLib> = CurrencyDisplayNameLib::class.java
        internal val lib: CurrencyDisplayNameLib = Native.load("icu4x", libClass)
        @JvmStatic
        
        /**
         * Looks up the localized display name for an ISO 4217 currency code using compiled data.
         *
         * See the [Rust documentation for `new_with_fallback`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/display_name/struct.CurrencyDisplayName.html#method.new_with_fallback) for more information.
         *
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/display_name/struct.CurrencyDisplayName.html#method.try_new) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forCode(locale: Locale, currencyCode: String, fallback: CurrencyDisplayNameFallback): Result<String> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_CurrencyDisplayName_for_code_mv1(locale.handle, currencyCodeSliceMemory.slice, fallback.toNative(), write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return CurrencyDisplayNameErrorError(CurrencyDisplayNameError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Looks up the localized display name for an ISO 4217 currency code using a particular
         * data source.
         *
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/display_name/struct.CurrencyDisplayName.html#method.try_new) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forCodeWithProvider(provider: DataProvider, locale: Locale, currencyCode: String, fallback: CurrencyDisplayNameFallback): Result<String> {
            val currencyCodeSliceMemory = PrimitiveArrayTools.borrowUtf8(currencyCode)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_CurrencyDisplayName_for_code_with_provider_mv1(provider.handle, locale.handle, currencyCodeSliceMemory.slice, fallback.toNative(), write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return CurrencyDisplayNameErrorError(CurrencyDisplayNameError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencyCodeSliceMemory.close()
            }
        }
    }

}