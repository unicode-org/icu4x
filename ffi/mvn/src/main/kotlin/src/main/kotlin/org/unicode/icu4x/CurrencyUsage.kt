package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface CurrencyUsageLib: Library {
}
/**
 * Controls whether currency formatting uses standard or accounting patterns.
 *
 * Corresponds to ECMA-402 `currencySign`.
 *
 * See the [Rust documentation for `CurrencyUsage`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/options/enum.CurrencyUsage.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
*/
enum class CurrencyUsage {
    Standard,
    Accounting;

    fun toNative(): Int {
        return this.ordinal
    }


    companion object {
        internal val libClass: Class<CurrencyUsageLib> = CurrencyUsageLib::class.java
        internal val lib: CurrencyUsageLib = Native.load("icu4x", libClass) 
        fun fromNative(native: Int): CurrencyUsage {
            return CurrencyUsage.entries[native]
        }

        fun default(): CurrencyUsage {
            return Standard
        }
    }
}
