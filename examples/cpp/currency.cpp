// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#include <icu4x/CurrencyDisplayName.hpp>
#include <icu4x/CurrencyDisplayNameError.hpp>
#include <icu4x/CurrencyDisplayNameFallback.hpp>
#include <icu4x/CurrencyFormatter.hpp>
#include <icu4x/CurrencyFormatterError.hpp>
#include <icu4x/CurrencyFormatterOptionsV1.hpp>
#include <icu4x/CurrencySign.hpp>
#include <icu4x/CurrencyUsage.hpp>
#include <icu4x/Decimal.hpp>
#include <icu4x/Locale.hpp>
#include <icu4x/Logger.hpp>

#include <iostream>
#include <memory>
#include <string>

using namespace icu4x;

int main() {
    Logger::init_simple_logger();
    std::unique_ptr<Locale> en_us = Locale::from_string("en-US").ok().value();

    // 1. Standard symbol currency formatting
    {
        CurrencyFormatterOptionsV1 options = {};
        std::unique_ptr<CurrencyFormatter> fmt =
            CurrencyFormatter::create_symbol_v1(*en_us, "USD", options).ok().value();

        std::unique_ptr<Decimal> value = Decimal::from_string("12345.67").ok().value();
        std::string out = fmt->format(*value);
        std::cout << "Currency (symbol): " << out << std::endl;
        if (out != "$12,345.67") {
            std::cout << "Unexpected output: " << out << std::endl;
            return 1;
        }
    }

    // 2. Narrow symbol vs standard symbol (CAD in en-US)
    {
        CurrencyFormatterOptionsV1 options = {};
        std::unique_ptr<CurrencyFormatter> sym_fmt =
            CurrencyFormatter::create_symbol_v1(*en_us, "CAD", options).ok().value();
        std::unique_ptr<CurrencyFormatter> narrow_fmt =
            CurrencyFormatter::create_symbol_narrow_v1(*en_us, "CAD", options).ok().value();

        std::unique_ptr<Decimal> value = Decimal::from_string("100").ok().value();
        std::string sym_out = sym_fmt->format(*value);
        std::string narrow_out = narrow_fmt->format(*value);
        std::cout << "Currency CAD (symbol / narrow): " << sym_out << " / " << narrow_out
                  << std::endl;
        if (sym_out != "CA$100.00" || narrow_out != "$100.00") {
            std::cout << "Unexpected CAD output" << std::endl;
            return 1;
        }
    }

    // 3. Code, Name, and NoCurrency displays
    {
        std::unique_ptr<Decimal> value = Decimal::from_string("12345.67").ok().value();
        CurrencyFormatterOptionsV1 options = {};

        std::unique_ptr<CurrencyFormatter> code_fmt =
            CurrencyFormatter::create_code_v1(*en_us, "USD", options).ok().value();
        std::string code_out = code_fmt->format(*value);
        std::cout << "Currency (code): " << code_out << std::endl;
        if (code_out != "USD\xC2\xA0" "12,345.67") {
            std::cout << "Unexpected code output: " << code_out << std::endl;
            return 1;
        }

        std::unique_ptr<CurrencyFormatter> name_fmt =
            CurrencyFormatter::create_name(*en_us, "USD").ok().value();
        std::string name_out = name_fmt->format(*value);
        std::cout << "Currency (name): " << name_out << std::endl;
        if (name_out != "12,345.67 US dollars") {
            std::cout << "Unexpected name output: " << name_out << std::endl;
            return 1;
        }

        std::unique_ptr<CurrencyFormatter> no_curr_fmt =
            CurrencyFormatter::create_no_currency_v1(*en_us, "USD", options).ok().value();
        std::string no_curr_out = no_curr_fmt->format(*value);
        std::cout << "Currency (no_currency): " << no_curr_out << std::endl;
        if (no_curr_out != "12,345.67") {
            std::cout << "Unexpected no_currency output: " << no_curr_out << std::endl;
            return 1;
        }
    }

    // 4. Accounting sign for negative values
    {
        CurrencyFormatterOptionsV1 options = {};
        options.sign = CurrencySign::Accounting;
        std::unique_ptr<CurrencyFormatter> fmt =
            CurrencyFormatter::create_symbol_v1(*en_us, "USD", options).ok().value();

        std::unique_ptr<Decimal> value = Decimal::from_string("-1234.56").ok().value();
        std::string out = fmt->format(*value);
        std::cout << "Currency (accounting): " << out << std::endl;
        if (out != "($1,234.56)") {
            std::cout << "Unexpected accounting output: " << out << std::endl;
            return 1;
        }
    }

    // 5. Compact short and compact long currency formatting
    {
        std::unique_ptr<Decimal> value = Decimal::from_string("12345.67").ok().value();
        CurrencyFormatterOptionsV1 options = {};

        std::unique_ptr<CurrencyFormatter> short_fmt =
            CurrencyFormatter::create_compact_symbol_v1(*en_us, "USD", options).ok().value();
        std::string short_out = short_fmt->format(*value);
        std::cout << "Currency (compact short): " << short_out << std::endl;
        if (short_out != "$12K") {
            std::cout << "Unexpected compact short output: " << short_out << std::endl;
            return 1;
        }

        std::unique_ptr<CurrencyFormatter> long_fmt =
            CurrencyFormatter::create_compact_long_symbol_v1(*en_us, "USD", options).ok().value();
        std::string long_out = long_fmt->format(*value);
        std::cout << "Currency (compact long): " << long_out << std::endl;
        if (long_out != "$12 thousand") {
            std::cout << "Unexpected compact long output: " << long_out << std::endl;
            return 1;
        }

        std::unique_ptr<CurrencyFormatter> compact_name_fmt =
            CurrencyFormatter::create_compact_name(*en_us, "USD").ok().value();
        std::string compact_name_out = compact_name_fmt->format(*value);
        std::cout << "Currency (compact name): " << compact_name_out << std::endl;
        if (compact_name_out != "12K US dollars") {
            std::cout << "Unexpected compact name output: " << compact_name_out << std::endl;
            return 1;
        }
    }

    // 6. Invalid currency code returns CurrencyFormatterError::InvalidCurrencyCode
    {
        CurrencyFormatterOptionsV1 options = {};
        auto res = CurrencyFormatter::create_symbol_v1(*en_us, "INVALID", options);
        if (res.is_ok() ||
            std::move(res).err().value() != CurrencyFormatterError::InvalidCurrencyCode) {
            std::cout << "Expected InvalidCurrencyCode error" << std::endl;
            return 1;
        }
    }

    // 7. Cash usage: cash amounts in CAD are multiples of 0.05
    {
        std::unique_ptr<Locale> en_ca = Locale::from_string("en-CA").ok().value();
        CurrencyFormatterOptionsV1 options = {};
        options.usage = CurrencyUsage::Cash;
        std::unique_ptr<CurrencyFormatter> fmt =
            CurrencyFormatter::create_symbol_v1(*en_ca, "CAD", options).ok().value();

        std::unique_ptr<Decimal> value = Decimal::from_string("1.03").ok().value();
        std::string out = fmt->format(*value);
        std::cout << "Currency (cash): " << out << std::endl;
        if (out != "$1.05") {
            std::cout << "Unexpected cash output: " << out << std::endl;
            return 1;
        }
    }

    // 8. CurrencyDisplayName with fallback=Code and fallback=None
    {
        std::unique_ptr<Locale> fr = Locale::from_string("fr").ok().value();
        auto usd_res = CurrencyDisplayName::for_code(*fr, "USD", CurrencyDisplayNameFallback::Code);
        if (!usd_res.is_ok()) {
            std::cout << "CurrencyDisplayName failed for USD" << std::endl;
            return 1;
        }
        std::string usd_out = std::move(usd_res).ok().value();
        std::cout << "Currency display name (fr, USD): " << usd_out << std::endl;
        if (usd_out != "dollar des États-Unis") {
            std::cout << "Unexpected CurrencyDisplayName output: " << usd_out << std::endl;
            return 1;
        }

        auto xyz_code = CurrencyDisplayName::for_code(*fr, "xyz", CurrencyDisplayNameFallback::Code);
        if (!xyz_code.is_ok() || std::move(xyz_code).ok().value() != "XYZ") {
            std::cout << "CurrencyDisplayName Code fallback failed for xyz" << std::endl;
            return 1;
        }

        auto xyz_none = CurrencyDisplayName::for_code(*fr, "XYZ", CurrencyDisplayNameFallback::None);
        if (xyz_none.is_ok() ||
            std::move(xyz_none).err().value() != CurrencyDisplayNameError::DataIdentifierNotFound) {
            std::cout << "CurrencyDisplayName None fallback unexpectedly succeeded for XYZ" << std::endl;
            return 1;
        }

        auto invalid_res = CurrencyDisplayName::for_code(*fr, "INVALID", CurrencyDisplayNameFallback::Code);
        if (invalid_res.is_ok() ||
            std::move(invalid_res).err().value() != CurrencyDisplayNameError::InvalidCurrencyCode) {
            std::cout << "CurrencyDisplayName expected InvalidCurrencyCode error" << std::endl;
            return 1;
        }
    }

    return 0;
}
