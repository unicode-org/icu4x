package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface CurrencyDisplayNameFallbackLib: Library {
}
/**
 * Strategy for handling missing currency display names in [CurrencyDisplayName].
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
*/
enum class CurrencyDisplayNameFallback {
    Code,
    None;

    fun toNative(): Int {
        return this.ordinal
    }


    companion object {
        internal val libClass: Class<CurrencyDisplayNameFallbackLib> = CurrencyDisplayNameFallbackLib::class.java
        internal val lib: CurrencyDisplayNameFallbackLib = Native.load("icu4x", libClass) 
        fun fromNative(native: Int): CurrencyDisplayNameFallback {
            return CurrencyDisplayNameFallback.entries[native]
        }

        fun default(): CurrencyDisplayNameFallback {
            return Code
        }
    }
}
