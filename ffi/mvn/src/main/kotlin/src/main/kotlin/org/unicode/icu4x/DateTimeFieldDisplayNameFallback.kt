package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface DateTimeFieldDisplayNameFallbackLib: Library {
}
/**
 * Strategy for handling missing display names in [DateTimeFieldDisplayName].
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
*/
enum class DateTimeFieldDisplayNameFallback {
    Code,
    None;

    fun toNative(): Int {
        return this.ordinal
    }


    companion object {
        internal val libClass: Class<DateTimeFieldDisplayNameFallbackLib> = DateTimeFieldDisplayNameFallbackLib::class.java
        internal val lib: DateTimeFieldDisplayNameFallbackLib = Native.load("icu4x", libClass) 
        fun fromNative(native: Int): DateTimeFieldDisplayNameFallback {
            return DateTimeFieldDisplayNameFallback.entries[native]
        }

        fun default(): DateTimeFieldDisplayNameFallback {
            return Code
        }
    }
}
