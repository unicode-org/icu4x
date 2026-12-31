package org.unicode.icu4x;
import com.sun.jna.Callback
import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure

internal interface LocaleNamesUnstableLib: Library {
    fun icu4x_LocaleNamesUnstable_destroy_mv1(handle: Pointer)
    fun icu4x_LocaleNamesUnstable_for_region_light_mv1(locale: Pointer, region: Slice, write: Pointer): OptionUnit
    fun icu4x_LocaleNamesUnstable_for_region_light_with_provider_mv1(provider: Pointer, locale: Pointer, region: Slice, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_region_tiny_mv1(locale: Pointer, region: Slice, write: Pointer): OptionUnit
    fun icu4x_LocaleNamesUnstable_for_region_tiny_with_provider_mv1(provider: Pointer, locale: Pointer, region: Slice, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_region_short_tiny_mv1(locale: Pointer, region: Slice, write: Pointer): OptionUnit
    fun icu4x_LocaleNamesUnstable_for_region_short_tiny_with_provider_mv1(provider: Pointer, locale: Pointer, region: Slice, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_region_short_light_mv1(locale: Pointer, region: Slice, write: Pointer): OptionUnit
    fun icu4x_LocaleNamesUnstable_for_region_short_light_with_provider_mv1(provider: Pointer, locale: Pointer, region: Slice, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_script_light_mv1(locale: Pointer, script: Slice, write: Pointer): OptionUnit
    fun icu4x_LocaleNamesUnstable_for_script_light_with_provider_mv1(provider: Pointer, locale: Pointer, script: Slice, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_script_tiny_mv1(locale: Pointer, script: Slice, write: Pointer): OptionUnit
    fun icu4x_LocaleNamesUnstable_for_script_tiny_with_provider_mv1(provider: Pointer, locale: Pointer, script: Slice, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_script_heavy_mv1(locale: Pointer, script: Slice, write: Pointer): OptionUnit
    fun icu4x_LocaleNamesUnstable_for_script_heavy_with_provider_mv1(provider: Pointer, locale: Pointer, script: Slice, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_script_short_heavy_mv1(locale: Pointer, script: Slice, write: Pointer): OptionUnit
    fun icu4x_LocaleNamesUnstable_for_script_short_heavy_with_provider_mv1(provider: Pointer, locale: Pointer, script: Slice, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_variant_heavy_mv1(locale: Pointer, variant: Slice, write: Pointer): OptionUnit
    fun icu4x_LocaleNamesUnstable_for_variant_heavy_with_provider_mv1(provider: Pointer, locale: Pointer, variant: Slice, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_light_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_light_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_light_with_fallback_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_light_with_fallback_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_tiny_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_tiny_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_tiny_with_fallback_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_tiny_with_fallback_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_light_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_light_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_light_with_fallback_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_light_with_fallback_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_long_light_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_long_light_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_long_light_with_fallback_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_long_light_with_fallback_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_menu_light_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_menu_light_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_menu_light_with_fallback_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_menu_light_with_fallback_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_light_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_light_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_light_with_fallback_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_light_with_fallback_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_heavy_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_heavy_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_heavy_with_fallback_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_heavy_with_fallback_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_heavy_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_heavy_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_heavy_with_fallback_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_heavy_with_fallback_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_long_heavy_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_long_heavy_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_long_heavy_with_fallback_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_long_heavy_with_fallback_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_menu_heavy_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_menu_heavy_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_menu_heavy_with_fallback_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_menu_heavy_with_fallback_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_heavy_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_heavy_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_heavy_with_fallback_mv1(locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
    fun icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_heavy_with_fallback_with_provider_mv1(provider: Pointer, locale: Pointer, langid: Pointer, languageDisplay: Int, write: Pointer): ResultUnitInt
}
/**
 * This struct holds free functions for loading display names for languages, scripts,
 * regions, and language identifiers.
 *
 * See the [Rust documentation for `RegionDisplayName`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.RegionDisplayName.html) for more information.
 *
 * See the [Rust documentation for `ScriptDisplayName`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.ScriptDisplayName.html) for more information.
 *
 * See the [Rust documentation for `VariantDisplayName`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.VariantDisplayName.html) for more information.
 *
 * See the [Rust documentation for `LanguageIdentifierDisplayName`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class LocaleNamesUnstable internal constructor (
    internal val handle: Pointer,
    // These ensure that anything that is borrowed is kept alive and not cleaned
    // up by the garbage collector.
    internal val selfEdges: List<Any>,
    internal var owned: Boolean,
)  {

    init {
        if (this.owned) {
            this.registerCleaner()
        }
    }

    private class LocaleNamesUnstableCleaner(val handle: Pointer, val lib: LocaleNamesUnstableLib) : Runnable {
        override fun run() {
            lib.icu4x_LocaleNamesUnstable_destroy_mv1(handle)
        }
    }
    private fun registerCleaner() {
        CLEANER.register(this, LocaleNamesUnstable.LocaleNamesUnstableCleaner(handle, LocaleNamesUnstable.lib));
    }

    companion object {
        internal val libClass: Class<LocaleNamesUnstableLib> = LocaleNamesUnstableLib::class.java
        internal val lib: LocaleNamesUnstableLib = Native.load("icu4x", libClass)
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.RegionDisplayName.html#method.try_new_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forRegionLight(locale: Locale, region: String): String? {
            val regionSliceMemory = PrimitiveArrayTools.borrowUtf8(region)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_region_light_mv1(locale.handle, regionSliceMemory.slice, write);
            try {
                
                returnVal.option() ?: return null

                val returnString = DW.writeToString(write)
                return returnString
                                        
            } finally {
                regionSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.RegionDisplayName.html#method.try_new_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forRegionLightWithProvider(provider: DataProvider, locale: Locale, region: String): Result<String> {
            val regionSliceMemory = PrimitiveArrayTools.borrowUtf8(region)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_region_light_with_provider_mv1(provider.handle, locale.handle, regionSliceMemory.slice, write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                regionSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_tiny`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.RegionDisplayName.html#method.try_new_tiny) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forRegionTiny(locale: Locale, region: String): String? {
            val regionSliceMemory = PrimitiveArrayTools.borrowUtf8(region)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_region_tiny_mv1(locale.handle, regionSliceMemory.slice, write);
            try {
                
                returnVal.option() ?: return null

                val returnString = DW.writeToString(write)
                return returnString
                                        
            } finally {
                regionSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_tiny`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.RegionDisplayName.html#method.try_new_tiny) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forRegionTinyWithProvider(provider: DataProvider, locale: Locale, region: String): Result<String> {
            val regionSliceMemory = PrimitiveArrayTools.borrowUtf8(region)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_region_tiny_with_provider_mv1(provider.handle, locale.handle, regionSliceMemory.slice, write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                regionSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_short_tiny`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.RegionDisplayName.html#method.try_new_short_tiny) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forRegionShortTiny(locale: Locale, region: String): String? {
            val regionSliceMemory = PrimitiveArrayTools.borrowUtf8(region)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_region_short_tiny_mv1(locale.handle, regionSliceMemory.slice, write);
            try {
                
                returnVal.option() ?: return null

                val returnString = DW.writeToString(write)
                return returnString
                                        
            } finally {
                regionSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_short_tiny`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.RegionDisplayName.html#method.try_new_short_tiny) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forRegionShortTinyWithProvider(provider: DataProvider, locale: Locale, region: String): Result<String> {
            val regionSliceMemory = PrimitiveArrayTools.borrowUtf8(region)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_region_short_tiny_with_provider_mv1(provider.handle, locale.handle, regionSliceMemory.slice, write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                regionSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_short_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.RegionDisplayName.html#method.try_new_short_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forRegionShortLight(locale: Locale, region: String): String? {
            val regionSliceMemory = PrimitiveArrayTools.borrowUtf8(region)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_region_short_light_mv1(locale.handle, regionSliceMemory.slice, write);
            try {
                
                returnVal.option() ?: return null

                val returnString = DW.writeToString(write)
                return returnString
                                        
            } finally {
                regionSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_short_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.RegionDisplayName.html#method.try_new_short_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forRegionShortLightWithProvider(provider: DataProvider, locale: Locale, region: String): Result<String> {
            val regionSliceMemory = PrimitiveArrayTools.borrowUtf8(region)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_region_short_light_with_provider_mv1(provider.handle, locale.handle, regionSliceMemory.slice, write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                regionSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.ScriptDisplayName.html#method.try_new_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forScriptLight(locale: Locale, script: String): String? {
            val scriptSliceMemory = PrimitiveArrayTools.borrowUtf8(script)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_script_light_mv1(locale.handle, scriptSliceMemory.slice, write);
            try {
                
                returnVal.option() ?: return null

                val returnString = DW.writeToString(write)
                return returnString
                                        
            } finally {
                scriptSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.ScriptDisplayName.html#method.try_new_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forScriptLightWithProvider(provider: DataProvider, locale: Locale, script: String): Result<String> {
            val scriptSliceMemory = PrimitiveArrayTools.borrowUtf8(script)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_script_light_with_provider_mv1(provider.handle, locale.handle, scriptSliceMemory.slice, write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                scriptSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_tiny`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.ScriptDisplayName.html#method.try_new_tiny) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forScriptTiny(locale: Locale, script: String): String? {
            val scriptSliceMemory = PrimitiveArrayTools.borrowUtf8(script)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_script_tiny_mv1(locale.handle, scriptSliceMemory.slice, write);
            try {
                
                returnVal.option() ?: return null

                val returnString = DW.writeToString(write)
                return returnString
                                        
            } finally {
                scriptSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_tiny`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.ScriptDisplayName.html#method.try_new_tiny) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forScriptTinyWithProvider(provider: DataProvider, locale: Locale, script: String): Result<String> {
            val scriptSliceMemory = PrimitiveArrayTools.borrowUtf8(script)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_script_tiny_with_provider_mv1(provider.handle, locale.handle, scriptSliceMemory.slice, write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                scriptSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.ScriptDisplayName.html#method.try_new_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forScriptHeavy(locale: Locale, script: String): String? {
            val scriptSliceMemory = PrimitiveArrayTools.borrowUtf8(script)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_script_heavy_mv1(locale.handle, scriptSliceMemory.slice, write);
            try {
                
                returnVal.option() ?: return null

                val returnString = DW.writeToString(write)
                return returnString
                                        
            } finally {
                scriptSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.ScriptDisplayName.html#method.try_new_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forScriptHeavyWithProvider(provider: DataProvider, locale: Locale, script: String): Result<String> {
            val scriptSliceMemory = PrimitiveArrayTools.borrowUtf8(script)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_script_heavy_with_provider_mv1(provider.handle, locale.handle, scriptSliceMemory.slice, write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                scriptSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_short_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.ScriptDisplayName.html#method.try_new_short_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forScriptShortHeavy(locale: Locale, script: String): String? {
            val scriptSliceMemory = PrimitiveArrayTools.borrowUtf8(script)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_script_short_heavy_mv1(locale.handle, scriptSliceMemory.slice, write);
            try {
                
                returnVal.option() ?: return null

                val returnString = DW.writeToString(write)
                return returnString
                                        
            } finally {
                scriptSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_short_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.ScriptDisplayName.html#method.try_new_short_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forScriptShortHeavyWithProvider(provider: DataProvider, locale: Locale, script: String): Result<String> {
            val scriptSliceMemory = PrimitiveArrayTools.borrowUtf8(script)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_script_short_heavy_with_provider_mv1(provider.handle, locale.handle, scriptSliceMemory.slice, write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                scriptSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.VariantDisplayName.html#method.try_new_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forVariantHeavy(locale: Locale, variant: String): String? {
            val variantSliceMemory = PrimitiveArrayTools.borrowUtf8(variant)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_variant_heavy_mv1(locale.handle, variantSliceMemory.slice, write);
            try {
                
                returnVal.option() ?: return null

                val returnString = DW.writeToString(write)
                return returnString
                                        
            } finally {
                variantSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * See the [Rust documentation for `try_new_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.VariantDisplayName.html#method.try_new_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forVariantHeavyWithProvider(provider: DataProvider, locale: Locale, variant: String): Result<String> {
            val variantSliceMemory = PrimitiveArrayTools.borrowUtf8(variant)
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_variant_heavy_with_provider_mv1(provider.handle, locale.handle, variantSliceMemory.slice, write);
            try {
                val nativeOkVal = returnVal.getNativeOk();
                if (nativeOkVal != null) {
                    
                    val returnString = DW.writeToString(write)
                    return returnString.ok()
                } else {
                    return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
                }
            } finally {
                variantSliceMemory.close()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierLight(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_light_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierLightWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_light_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierLightWithFallback(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_light_with_fallback_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierLightWithFallbackWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_light_with_fallback_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_tiny`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_tiny) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierTiny(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_tiny_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_tiny`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_tiny) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierTinyWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_tiny_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_tiny`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_tiny) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierTinyWithFallback(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_tiny_with_fallback_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_tiny`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_tiny) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierTinyWithFallbackWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_tiny_with_fallback_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_short_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortLight(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_light_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_short_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortLightWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_light_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_short_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortLightWithFallback(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_light_with_fallback_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_short_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortLightWithFallbackWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_light_with_fallback_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_long_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_long_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierLongLight(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_long_light_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_long_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_long_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierLongLightWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_long_light_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_long_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_long_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierLongLightWithFallback(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_long_light_with_fallback_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_long_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_long_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierLongLightWithFallbackWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_long_light_with_fallback_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_menu_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_menu_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierMenuLight(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_menu_light_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_menu_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_menu_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierMenuLightWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_menu_light_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_menu_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_menu_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierMenuLightWithFallback(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_menu_light_with_fallback_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_menu_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_menu_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierMenuLightWithFallbackWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_menu_light_with_fallback_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_short_menu_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_menu_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortMenuLight(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_light_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_short_menu_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_menu_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortMenuLightWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_light_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_short_menu_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_menu_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortMenuLightWithFallback(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_light_with_fallback_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_short_menu_light`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_menu_light) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortMenuLightWithFallbackWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_light_with_fallback_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierHeavy(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_heavy_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierHeavyWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_heavy_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierHeavyWithFallback(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_heavy_with_fallback_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierHeavyWithFallbackWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_heavy_with_fallback_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_short_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortHeavy(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_heavy_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_short_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortHeavyWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_heavy_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_short_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortHeavyWithFallback(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_heavy_with_fallback_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_short_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortHeavyWithFallbackWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_heavy_with_fallback_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_long_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_long_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierLongHeavy(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_long_heavy_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_long_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_long_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierLongHeavyWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_long_heavy_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_long_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_long_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierLongHeavyWithFallback(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_long_heavy_with_fallback_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_long_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_long_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierLongHeavyWithFallbackWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_long_heavy_with_fallback_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_menu_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_menu_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierMenuHeavy(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_menu_heavy_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_menu_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_menu_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierMenuHeavyWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_menu_heavy_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_menu_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_menu_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierMenuHeavyWithFallback(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_menu_heavy_with_fallback_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_menu_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_menu_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierMenuHeavyWithFallbackWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_menu_heavy_with_fallback_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_short_menu_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_menu_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortMenuHeavy(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_heavy_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, returning `DataError::IdentifierNotFound` if any subtag falls back to its raw BCP-47 code.
         *
         * See the [Rust documentation for `try_new_short_menu_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_menu_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortMenuHeavyWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_heavy_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using compiled data, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_short_menu_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_menu_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortMenuHeavyWithFallback(locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_heavy_with_fallback_mv1(locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
        @JvmStatic
        
        /**
         * Loads the display name for a language identifier using a data provider, falling back to raw BCP-47 subtags when localized names are missing (e.g. formatting `"it-Qabc-150"` in `en` as `"Italian (Qabc, Europe)"`).
         *
         * See the [Rust documentation for `try_new_short_menu_heavy`](https://docs.rs/icu/2.4.0/icu/locale/names/struct.LanguageIdentifierDisplayName.html#method.try_new_short_menu_heavy) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        fun forLanguageIdentifierShortMenuHeavyWithFallbackWithProvider(provider: DataProvider, locale: Locale, langid: Locale, languageDisplay: LanguageDisplayUnstable): Result<String> {
            val write = DW.lib.diplomat_buffer_write_create(0)
            val returnVal = lib.icu4x_LocaleNamesUnstable_for_language_identifier_short_menu_heavy_with_fallback_with_provider_mv1(provider.handle, locale.handle, langid.handle, languageDisplay.toNative(), write);
            val nativeOkVal = returnVal.getNativeOk();
            if (nativeOkVal != null) {
                
                val returnString = DW.writeToString(write)
                return returnString.ok()
            } else {
                return DataErrorError(DataError.fromNative(returnVal.getNativeErr()!!)).err()
            }
        }
    }

}