package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface PercentFormatterOptionsLib: Library {
}

internal class PercentFormatterOptionsNative: Structure(), Structure.ByValue {
    /**
     * How to display the percent sign and sign prefix.
     */
    @JvmField
    internal var display: OptionInt = OptionInt.none();
    /**
     * When to render grouping separators.
     */
    @JvmField
    internal var groupingStrategy: OptionInt = OptionInt.none();

    // Define the fields of the struct
    override fun getFieldOrder(): List<String> {
        return listOf("display", "groupingStrategy")
    }
}




internal class OptionPercentFormatterOptionsNative constructor(): Structure(), Structure.ByValue {
    @JvmField
    internal var value: PercentFormatterOptionsNative = PercentFormatterOptionsNative()

    @JvmField
    internal var isOk: Byte = 0

    // Define the fields of the struct
    override fun getFieldOrder(): List<String> {
        return listOf("value", "isOk")
    }

    internal fun option(): PercentFormatterOptionsNative? {
        if (isOk == 1.toByte()) {
            return value
        } else {
            return null
        }
    }


    constructor(value: PercentFormatterOptionsNative, isOk: Byte): this() {
        this.value = value
        this.isOk = isOk
    }

    companion object {
        internal fun some(value: PercentFormatterOptionsNative): OptionPercentFormatterOptionsNative {
            return OptionPercentFormatterOptionsNative(value, 1)
        }

        internal fun none(): OptionPercentFormatterOptionsNative {
            return OptionPercentFormatterOptionsNative(PercentFormatterOptionsNative(), 0)
        }
    }

}

/**
 * A bag of options defining how percentages will be formatted by [PercentFormatter].
 *
 * See the [Rust documentation for `PercentFormatterOptions`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/options/struct.PercentFormatterOptions.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class PercentFormatterOptions (var display: PercentDisplay?, var groupingStrategy: DecimalGroupingStrategy?) {
    companion object {

        internal val libClass: Class<PercentFormatterOptionsLib> = PercentFormatterOptionsLib::class.java
        internal val lib: PercentFormatterOptionsLib = Native.load("icu4x", libClass)
        val NATIVESIZE: Long = Native.getNativeSize(PercentFormatterOptionsNative::class.java).toLong()

        internal fun fromNative(nativeStruct: PercentFormatterOptionsNative): PercentFormatterOptions {
            val display: PercentDisplay? = nativeStruct.display.option()?.let { PercentDisplay.fromNative(it) }
            val groupingStrategy: DecimalGroupingStrategy? = nativeStruct.groupingStrategy.option()?.let { DecimalGroupingStrategy.fromNative(it) }

            return PercentFormatterOptions(display, groupingStrategy)
        }

    }
    internal fun toNative(): PercentFormatterOptionsNative {
        var native = PercentFormatterOptionsNative()
        native.display = this.display?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none()
        native.groupingStrategy = this.groupingStrategy?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none()
        return native
    }

}