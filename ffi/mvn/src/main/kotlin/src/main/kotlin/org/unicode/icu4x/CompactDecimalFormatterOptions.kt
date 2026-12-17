package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface CompactDecimalFormatterOptionsLib: Library {
}

internal class CompactDecimalFormatterOptionsNative: Structure(), Structure.ByValue {
    /**
     * When to render grouping separators.
     *
     * Default is [DecimalGroupingStrategy::Min2].
     */
    @JvmField
    internal var groupingStrategy: OptionInt = OptionInt.none();

    // Define the fields of the struct
    override fun getFieldOrder(): List<String> {
        return listOf("groupingStrategy")
    }
}




internal class OptionCompactDecimalFormatterOptionsNative constructor(): Structure(), Structure.ByValue {
    @JvmField
    internal var value: CompactDecimalFormatterOptionsNative = CompactDecimalFormatterOptionsNative()

    @JvmField
    internal var isOk: Byte = 0

    // Define the fields of the struct
    override fun getFieldOrder(): List<String> {
        return listOf("value", "isOk")
    }

    internal fun option(): CompactDecimalFormatterOptionsNative? {
        if (isOk == 1.toByte()) {
            return value
        } else {
            return null
        }
    }


    constructor(value: CompactDecimalFormatterOptionsNative, isOk: Byte): this() {
        this.value = value
        this.isOk = isOk
    }

    companion object {
        internal fun some(value: CompactDecimalFormatterOptionsNative): OptionCompactDecimalFormatterOptionsNative {
            return OptionCompactDecimalFormatterOptionsNative(value, 1)
        }

        internal fun none(): OptionCompactDecimalFormatterOptionsNative {
            return OptionCompactDecimalFormatterOptionsNative(CompactDecimalFormatterOptionsNative(), 0)
        }
    }

}

/**
 * A bag of options defining how numbers will be formatted by [CompactDecimalFormatter].
 *
 * See the [Rust documentation for `CompactDecimalFormatterOptions`](https://docs.rs/icu/2.4.0/icu/decimal/options/struct.CompactDecimalFormatterOptions.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CompactDecimalFormatterOptions (var groupingStrategy: DecimalGroupingStrategy?) {
    companion object {

        internal val libClass: Class<CompactDecimalFormatterOptionsLib> = CompactDecimalFormatterOptionsLib::class.java
        internal val lib: CompactDecimalFormatterOptionsLib = Native.load("icu4x", libClass)
        val NATIVESIZE: Long = Native.getNativeSize(CompactDecimalFormatterOptionsNative::class.java).toLong()

        internal fun fromNative(nativeStruct: CompactDecimalFormatterOptionsNative): CompactDecimalFormatterOptions {
            val groupingStrategy: DecimalGroupingStrategy? = nativeStruct.groupingStrategy.option()?.let { DecimalGroupingStrategy.fromNative(it) }

            return CompactDecimalFormatterOptions(groupingStrategy)
        }

    }
    internal fun toNative(): CompactDecimalFormatterOptionsNative {
        var native = CompactDecimalFormatterOptionsNative()
        native.groupingStrategy = this.groupingStrategy?.let { OptionInt.some(it.toNative()) } ?: OptionInt.none()
        return native
    }

}