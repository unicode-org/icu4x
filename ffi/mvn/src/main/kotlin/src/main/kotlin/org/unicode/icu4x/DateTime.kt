package org.unicode.icu4x

import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface DateTimeLib: Library {
    fun icu4x_DateTime_from_string_mv1(v: Slice, calendar: Pointer): ResultDateTimeNativeInt
}

internal class DateTimeNative: Structure(), Structure.ByValue {
    @JvmField
    internal var date: Pointer = Pointer(0);
    @JvmField
    internal var time: Pointer = Pointer(0);

    // Define the fields of the struct
    override fun getFieldOrder(): List<String> {
        return listOf("date", "time")
    }
}




internal class OptionDateTimeNative constructor(): Structure(), Structure.ByValue {
    @JvmField
    internal var value: DateTimeNative = DateTimeNative()

    @JvmField
    internal var isOk: Byte = 0

    // Define the fields of the struct
    override fun getFieldOrder(): List<String> {
        return listOf("value", "isOk")
    }

    internal fun option(): DateTimeNative? {
        if (isOk == 1.toByte()) {
            return value
        } else {
            return null
        }
    }


    constructor(value: DateTimeNative, isOk: Byte): this() {
        this.value = value
        this.isOk = isOk
    }

    companion object {
        internal fun some(value: DateTimeNative): OptionDateTimeNative {
            return OptionDateTimeNative(value, 1)
        }

        internal fun none(): OptionDateTimeNative {
            return OptionDateTimeNative(DateTimeNative(), 0)
        }
    }

}

/**
 * An ICU4X `DateTime` object capable of containing a date and time for any calendar.
 *
 * See the [Rust documentation for `DateTime`](https://docs.rs/icu/2.4.0/icu/time/struct.DateTime.html) for more information.
 */
class DateTime (var date: Date, var time: Time) {
    companion object {

        internal val libClass: Class<DateTimeLib> = DateTimeLib::class.java
        internal val lib: DateTimeLib = Native.load("icu4x", libClass)
        val NATIVESIZE: Long = Native.getNativeSize(DateTimeNative::class.java).toLong()

        internal fun fromNative(nativeStruct: DateTimeNative): DateTime {
            val date: Date = Date(nativeStruct.date, listOf(), true)
            val time: Time = Time(nativeStruct.time, listOf(), true)

            return DateTime(date, time)
        }

        @JvmStatic
        
        /**
         * Creates a new [DateTime] from an RFC-9557 string.
         *
         * See the [Rust documentation for `try_from_str`](https://docs.rs/icu/2.4.0/icu/time/struct.DateTime.html#method.try_from_str) for more information.
         */
        fun fromString(v: String, calendar: Calendar): Result<DateTime> {
            val vSliceMemory = PrimitiveArrayTools.borrowUtf8(v)
            
            val returnVal = lib.icu4x_DateTime_from_string_mv1(vSliceMemory.slice, calendar.handle);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    val returnStruct = DateTime.fromNative(nativeOkVal)
                    return returnStruct.ok()
                } else {
                    return Rfc9557ParseErrorError(Rfc9557ParseError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                vSliceMemory.close()
            }
        }
    }
}