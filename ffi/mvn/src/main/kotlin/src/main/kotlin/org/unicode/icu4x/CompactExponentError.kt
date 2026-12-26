package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

/**
 * An error due to an incorrect exponent passed to [CompactDecimalFormatter::format_with_exponent].
 *
 * Additional information: [1](https://docs.rs/icu/2.4.0/icu/decimal/error/struct.CompactExponentError.html)
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CompactExponentError (): Exception("Rust error result for CompactExponentError") {
    companion object {

    }
}