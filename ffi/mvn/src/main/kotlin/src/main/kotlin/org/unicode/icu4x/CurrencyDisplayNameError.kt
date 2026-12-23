package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface CurrencyDisplayNameErrorLib: Library {
}
/**
 * Errors returned when resolving a currency display name with [CurrencyDisplayName].
 *
 * Additional information: [1](https://docs.rs/icu_provider/2.4.0/icu_provider/struct.DataError.html), [2](https://docs.rs/icu_provider/2.4.0/icu_provider/enum.DataErrorKind.html)
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
*/
enum class CurrencyDisplayNameError(val inner: Int) {
    Unknown(0),
    InvalidCurrencyCode(2049),
    DataMarkerNotFound(1),
    DataIdentifierNotFound(2),
    DataInvalidRequest(3),
    DataInconsistentData(4),
    DataDowncast(5),
    DataDeserialize(6),
    DataCustom(7),
    DataIo(8);

    fun toNative(): Int {
        return this.inner
    }


    companion object {
        internal val libClass: Class<CurrencyDisplayNameErrorLib> = CurrencyDisplayNameErrorLib::class.java
        internal val lib: CurrencyDisplayNameErrorLib = Native.load("icu4x", libClass)
        fun fromNative(native: Int): CurrencyDisplayNameError {
            return when (native) {
                0 -> Unknown
                2049 -> InvalidCurrencyCode
                1 -> DataMarkerNotFound
                2 -> DataIdentifierNotFound
                3 -> DataInvalidRequest
                4 -> DataInconsistentData
                5 -> DataDowncast
                6 -> DataDeserialize
                7 -> DataCustom
                8 -> DataIo
                else -> throw RuntimeException("Failed to find variant ${native} of type CurrencyDisplayNameError")
            }
        }

        fun default(): CurrencyDisplayNameError {
            return Unknown
        }
    }
}
class CurrencyDisplayNameErrorError internal constructor(internal val value: CurrencyDisplayNameError): Exception("Rust error result for CurrencyDisplayNameError") {
    override fun toString(): String {
        return "CurrencyDisplayNameError error with value " + value
    }

    fun getValue(): CurrencyDisplayNameError = value
}
