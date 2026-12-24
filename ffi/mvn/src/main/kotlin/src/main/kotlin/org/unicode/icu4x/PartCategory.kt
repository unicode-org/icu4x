package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface PartCategoryLib: Library {
    fun icu4x_PartCategory_as_str_mv1(inner: Int): OptionSlice
}
/**
 * The category of a [PartKind], corresponding to [writeable::Part::category].
 *
 * Discriminants match the high bits (`kind >> 8`) of the corresponding [PartKind] values.
 *
 * See the [Rust documentation for `category`](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html#structfield.category) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
*/
enum class PartCategory {
    Unknown,
    Writeable,
    List,
    DecimalDigits,
    DecimalSymbols,
    Datetime,
    DatetimeRange,
    Relativetime,
    Duration,
    Percent,
    DecimalCompact;

    fun toNative(): Int {
        return this.ordinal
    }


    companion object {
        internal val libClass: Class<PartCategoryLib> = PartCategoryLib::class.java
        internal val lib: PartCategoryLib = Native.load("icu4x", libClass) 
        fun fromNative(native: Int): PartCategory {
            return PartCategory.entries[native]
        }

        fun default(): PartCategory {
            return Unknown
        }
    }
    
    /**
     * Returns the string name of this [PartCategory], corresponding to
     * [writeable::Part::category] (for example `"list"`, `"decimalDigits"`, `"datetime"`).
     *
     * Returns `None` for [PartCategory::Unknown] or if the corresponding component feature
     * is not enabled in this build.
     *
     * See the [Rust documentation for `category`](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html#structfield.category) for more information.
     *
     * 🚧 This API is unstable and may experience breaking changes outside major releases.
     */
    fun asStr(): String? {
        
        val returnVal = lib.icu4x_PartCategory_as_str_mv1(this.toNative());
        
        val intermediateOption = returnVal.option() ?: return null
            return PrimitiveArrayTools.getUtf8(intermediateOption)
                                
    }
}
