package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface CurrencyFormatterOptionsLib: Library {
}

internal class CurrencyFormatterOptionsNative: Structure(), Structure.ByValue {
    /**
     * Whether to use standard or accounting currency patterns.
     *
     * Default is [CurrencySign::Standard].
     */
    @JvmField
    internal var sign: OptionInt = OptionInt.none();
    /**
     * Whether to round the amount for standard or cash use.
     *
     * Default is [CurrencyUsage::Standard].
     */
    @JvmField
    internal var usage: OptionInt = OptionInt.none();

    // Define the fields of the struct
    override fun getFieldOrder(): List<String> {
        return listOf("sign", "usage")
    }
}




internal class OptionCurrencyFormatterOptionsNative constructor(): Structure(), Structure.ByValue {
    @JvmField
    internal var value: CurrencyFormatterOptionsNative = CurrencyFormatterOptionsNative()

    @JvmField
    internal var isOk: Byte = 0

    // Define the fields of the struct
    override fun getFieldOrder(): List<String> {
        return listOf("value", "isOk")
    }

    internal fun option(): CurrencyFormatterOptionsNative? {
        if (isOk == 1.toByte()) {
            return value
        } else {
            return null
        }
    }


    constructor(value: CurrencyFormatterOptionsNative, isOk: Byte): this() {
        this.value = value
        this.isOk = isOk
    }

    companion object {
        internal fun some(value: CurrencyFormatterOptionsNative): OptionCurrencyFormatterOptionsNative {
            return OptionCurrencyFormatterOptionsNative(value, 1)
        }

        internal fun none(): OptionCurrencyFormatterOptionsNative {
            return OptionCurrencyFormatterOptionsNative(CurrencyFormatterOptionsNative(), 0)
        }
    }

}

/**
 * A bag of options defining how monetary amounts will be formatted by [CurrencyFormatter].
 *
 * See the [Rust documentation for `CurrencyFormatterOptions`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/options/struct.CurrencyFormatterOptions.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CurrencyFormatterOptions (var sign: CurrencySign?, var usage: CurrencyUsage?) {
    companion object {

        internal val libClass: Class<CurrencyFormatterOptionsLib> = CurrencyFormatterOptionsLib::class.java
        internal val lib: CurrencyFormatterOptionsLib = Native.load("icu4x", libClass)
        val NATIVESIZE: Long = Native.getNativeSize(CurrencyFormatterOptionsNative::class.java).toLong()

        internal fun fromNative(nativeStruct: CurrencyFormatterOptionsNative): CurrencyFormatterOptions {
            val sign: CurrencySign? = nativeStruct.sign.option()?.let { CurrencySign.fromNative(it) }
            val usage: CurrencyUsage? = nativeStruct.usage.option()?.let { CurrencyUsage.fromNative(it) }

            return CurrencyFormatterOptions(sign, usage)
        }

    }
    internal fun toNative(): CurrencyFormatterOptionsNative {
        var native = CurrencyFormatterOptionsNative()
        native.sign = this.sign?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none()
        native.usage = this.usage?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none()
        return native
    }

}