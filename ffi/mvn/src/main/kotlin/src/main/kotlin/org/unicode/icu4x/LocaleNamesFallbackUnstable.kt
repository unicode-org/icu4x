package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface LocaleNamesFallbackUnstableLib: Library {
}
/**
 * Strategy for handling missing display names in [LocaleNamesUnstable].
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
*/
enum class LocaleNamesFallbackUnstable {
    Code,
    None;

    fun toNative(): Int {
        return this.ordinal
    }


    companion object {
        internal val libClass: Class<LocaleNamesFallbackUnstableLib> = LocaleNamesFallbackUnstableLib::class.java
        internal val lib: LocaleNamesFallbackUnstableLib = Native.load("icu4x", libClass) 
        fun fromNative(native: Int): LocaleNamesFallbackUnstable {
            return LocaleNamesFallbackUnstable.entries[native]
        }

        fun default(): LocaleNamesFallbackUnstable {
            return Code
        }
    }
}
