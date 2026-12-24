package org.unicode.icu4x;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface CurrencyNamesUnstableLib: Library {
    fun icu4x_CurrencyNamesUnstable_destroy_mv1(handle: Pointer)
    fun icu4x_CurrencyNamesUnstable_for_currency_mv1(locale: Pointer, currency: Slice, write: Pointer): OptionUnit
    fun icu4x_CurrencyNamesUnstable_for_currency_with_provider_mv1(provider: Pointer, locale: Pointer, currency: Slice, write: Pointer): ResultUnitInt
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
class CurrencyNamesUnstable internal constructor (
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

    private class CurrencyNamesUnstableCleaner(val handle: Pointer, val lib: CurrencyNamesUnstableLib) : Runnable {
        override fun run() {
            lib.icu4x_CurrencyNamesUnstable_destroy_mv1(handle)
        }
    }
    private fun registerCleaner() {
        CLEANER.register(this, CurrencyNamesUnstable.CurrencyNamesUnstableCleaner(handle, CurrencyNamesUnstable.lib));
    }

    companion object {
        internal val libClass: Class<CurrencyNamesUnstableLib> = CurrencyNamesUnstableLib::class.java
        internal val lib: CurrencyNamesUnstableLib = Native.load("icu4x", libClass)
        @JvmStatic
        
        /**
         * Looks up the localized display name for an ISO 4217 currency code using compiled data.
         *
         * Returns `None` if the currency code is not valid 3-letter ASCII alphabetic or if the
         * locale has no display name for the currency.
         *
         * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/display_name/struct.CurrencyDisplayName.html#method.try_new) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forCurrency(locale: Locale, currency: String): String? {
            val currencySliceMemory = PrimitiveArrayTools.borrowUtf8(currency)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_CurrencyNamesUnstable_for_currency_mv1(locale.handle, currencySliceMemory.slice, write);
            try {
                
                returnVal.option() ?: return null

                val returnString = DW.writeToString(write)
                return returnString
                                        
            } finally {
                currencySliceMemory.close()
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
        fun forCurrencyWithProvider(provider: DataProvider, locale: Locale, currency: String): Result<String> {
            val currencySliceMemory = PrimitiveArrayTools.borrowUtf8(currency)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_CurrencyNamesUnstable_for_currency_with_provider_mv1(provider.handle, locale.handle, currencySliceMemory.slice, write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                currencySliceMemory.close()
            }
        }
    }

}