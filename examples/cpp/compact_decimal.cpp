// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#include <icu4x/CompactDecimalFormatter.hpp>
#include <icu4x/CompactDecimalFormatterOptionsV1.hpp>
#include <icu4x/CompactExponentError.hpp>
#include <icu4x/Decimal.hpp>
#include <icu4x/DecimalGroupingStrategy.hpp>
#include <icu4x/Locale.hpp>
#include <icu4x/Logger.hpp>

#include <iostream>
#include <memory>
#include <string>

using namespace icu4x;

int main() {
    Logger::init_simple_logger();
    std::unique_ptr<Locale> en = Locale::from_string("en").ok().value();
    std::unique_ptr<Locale> fr = Locale::from_string("fr").ok().value();

    // 1. Short compact formatting
    {
        CompactDecimalFormatterOptionsV1 options = {};
        std::unique_ptr<CompactDecimalFormatter> fmt =
            CompactDecimalFormatter::create_short_v1(*en, options).ok().value();

        std::unique_ptr<Decimal> value = Decimal::from(2207);
        std::string out = fmt->format(*value);
        std::cout << "Compact short (en, 2207): " << out << std::endl;
        if (out != "2.2K") {
            std::cout << "Unexpected output: " << out << std::endl;
            return 1;
        }
    }

    // 2. Long compact formatting
    {
        CompactDecimalFormatterOptionsV1 options = {};
        std::unique_ptr<CompactDecimalFormatter> fmt =
            CompactDecimalFormatter::create_long_v1(*fr, options).ok().value();

        std::unique_ptr<Decimal> value = Decimal::from(35357670);
        std::string out = fmt->format(*value);
        std::cout << "Compact long (fr, 35357670): " << out << std::endl;
        if (out != "35 millions") {
            std::cout << "Unexpected output: " << out << std::endl;
            return 1;
        }

        // 3. compact_exponent_for_magnitude + format_with_exponent
        uint8_t exp = fmt->compact_exponent_for_magnitude(6);
        if (exp != 6) {
            std::cout << "Expected exponent 6 for fr, got " << static_cast<int>(exp) << std::endl;
            return 1;
        }

        std::unique_ptr<Decimal> sig = Decimal::from_string("1.20").ok().value();
        std::string out_exp = fmt->format_with_exponent(*sig, 6).ok().value();
        if (out_exp != "1,20 million") {
            std::cout << "Unexpected format_with_exponent output: " << out_exp << std::endl;
            return 1;
        }

        // Wrong exponent returns CompactExponentError
        auto err_res = fmt->format_with_exponent(*sig, 5);
        if (err_res.is_ok()) {
            std::cout << "Expected CompactExponentError for invalid exponent" << std::endl;
            return 1;
        }
    }

    // 4. GroupingStrategy::Always on compact formatter
    {
        CompactDecimalFormatterOptionsV1 options = {};
        options.grouping_strategy = DecimalGroupingStrategy::Always;
        std::unique_ptr<CompactDecimalFormatter> fmt =
            CompactDecimalFormatter::create_short_v1(*en, options).ok().value();

        std::unique_ptr<Decimal> value = Decimal::from_string("1000000000000000").ok().value();
        std::string out = fmt->format(*value);
        std::cout << "Compact short (en, Always grouping): " << out << std::endl;
        if (out != "1,000T") {
            std::cout << "Unexpected output: " << out << std::endl;
            return 1;
        }
    }

    return 0;
}
