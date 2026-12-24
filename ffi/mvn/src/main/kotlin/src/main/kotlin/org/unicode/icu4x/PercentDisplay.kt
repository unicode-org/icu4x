package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface PercentDisplayLib: Library {
}
/**
 * Configuration for how a percentage is displayed by [PercentFormatter].
 *
 * See the [Rust documentation for `Display`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/options/enum.Display.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
*/
enum class PercentDisplay {
    Standard,
    Approximate,
    ExplicitSign;

    fun toNative(): Int {
        return this.ordinal
    }


    companion object {
        internal val libClass: Class<PercentDisplayLib> = PercentDisplayLib::class.java
        internal val lib: PercentDisplayLib = Native.load("icu4x", libClass) 
        fun fromNative(native: Int): PercentDisplay {
            return PercentDisplay.entries[native]
        }

        fun default(): PercentDisplay {
            return Standard
        }
    }
}
