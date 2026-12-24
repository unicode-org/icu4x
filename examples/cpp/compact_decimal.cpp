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
#include <icu4x/PartCategory.hpp>
#include <icu4x/PartKind.hpp>
#include <icu4x/PartSpan.hpp>
#include <icu4x/Parts.hpp>

#include <iostream>
#include <memory>
#include <optional>
#include <string>
#include <string_view>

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

    // 5. format_to_parts / format_to_parts16 (NBSP whitespace trimming + UTF-8/UTF-16 offsets)
    {
        std::unique_ptr<Locale> de = Locale::from_string("de-DE").ok().value();
        CompactDecimalFormatterOptionsV1 options = {};
        std::unique_ptr<CompactDecimalFormatter> fmt =
            CompactDecimalFormatter::create_short_v1(*de, options).ok().value();

        std::unique_ptr<Decimal> value = Decimal::from(987654321);
        std::unique_ptr<Parts> parts = Parts::create();
        std::string out = fmt->format_to_parts(*value, *parts);
        if (out != "988\u00a0Mio.") {
            std::cout << "Unexpected de-DE output: " << out << std::endl;
            return 1;
        }
        if (parts->len() != 2) {
            std::cout << "Expected 2 parts for de-DE 987654321, got " << parts->len() << std::endl;
            return 1;
        }
        PartSpan int_span = (*parts)[0].value();
        PartSpan compact_span = (*parts)[1].value();
        std::string_view int_str(out.data() + int_span.start, int_span.end - int_span.start);
        std::string_view compact_str(out.data() + compact_span.start, compact_span.end - compact_span.start);
        if (int_span.kind != PartKind::DecimalDigitsInteger || int_span.start != 0 || int_span.end != 3 ||
            int_str != "988") {
            std::cout << "Unexpected integer span in UTF-8 output" << std::endl;
            return 1;
        }
        if (compact_span.kind != PartKind::DecimalCompactCompact ||
            compact_span.kind.category() != PartCategory::DecimalCompact ||
            PartCategory(PartCategory::DecimalCompact).as_str() != "decimalCompact" ||
            compact_span.kind.as_str() != "compact" ||
            compact_span.start != 5 || compact_span.end != 9 || compact_str != "Mio.") {
            std::cout << "Unexpected compact span in UTF-8 output" << std::endl;
            return 1;
        }

        std::u16string out16 = fmt->format_to_parts16(*value, *parts);
        if (out16 != u"988\u00a0Mio." || parts->len() != 2) {
            std::cout << "Unexpected UTF-16 output or part count" << std::endl;
            return 1;
        }
        PartSpan int_span16 = (*parts)[0].value();
        PartSpan compact_span16 = (*parts)[1].value();
        std::u16string_view int_str16(out16.data() + int_span16.start, int_span16.end - int_span16.start);
        std::u16string_view compact_str16(out16.data() + compact_span16.start, compact_span16.end - compact_span16.start);
        if (int_span16.kind != PartKind::DecimalDigitsInteger || int_span16.start != 0 || int_span16.end != 3 ||
            int_str16 != u"988" ||
            compact_span16.kind != PartKind::DecimalCompactCompact || compact_span16.start != 4 ||
            compact_span16.end != 8 || compact_str16 != u"Mio.") {
            std::cout << "Unexpected spans in UTF-16 output" << std::endl;
            return 1;
        }
    }

    // 6. Negative signed compact formatting parts (en, -2207 -> -2.2K)
    {
        CompactDecimalFormatterOptionsV1 options = {};
        std::unique_ptr<CompactDecimalFormatter> fmt =
            CompactDecimalFormatter::create_short_v1(*en, options).ok().value();

        std::unique_ptr<Decimal> value = Decimal::from(-2207);
        std::unique_ptr<Parts> parts = Parts::create();
        std::string out = fmt->format_to_parts(*value, *parts);
        if (out != "-2.2K" || parts->len() != 5) {
            std::cout << "Unexpected en -2207 output or part count: " << out << std::endl;
            return 1;
        }
        if ((*parts)[0].value().kind != PartKind::DecimalSymbolsMinusSign ||
            (*parts)[1].value().kind != PartKind::DecimalDigitsInteger ||
            (*parts)[2].value().kind != PartKind::DecimalSymbolsDecimal ||
            (*parts)[3].value().kind != PartKind::DecimalDigitsFraction ||
            (*parts)[4].value().kind != PartKind::DecimalCompactCompact) {
            std::cout << "Unexpected part kinds for en -2207" << std::endl;
            return 1;
        }
    }

    // 7. format_with_exponent_to_parts / format_with_exponent_to_parts16 (fr long)
    {
        CompactDecimalFormatterOptionsV1 options = {};
        std::unique_ptr<CompactDecimalFormatter> fmt =
            CompactDecimalFormatter::create_long_v1(*fr, options).ok().value();

        std::unique_ptr<Parts> parts = Parts::create();
        std::unique_ptr<Decimal> sig = Decimal::from_string("1.20").ok().value();
        std::string out = fmt->format_with_exponent_to_parts(*sig, 6, *parts).ok().value();
        if (out != "1,20 million" || parts->len() != 4) {
            std::cout << "Unexpected fr format_with_exponent_to_parts output: " << out << std::endl;
            return 1;
        }
        PartSpan compact_span = (*parts)[3].value();
        std::string_view compact_str(out.data() + compact_span.start, compact_span.end - compact_span.start);
        if ((*parts)[0].value().kind != PartKind::DecimalDigitsInteger ||
            (*parts)[1].value().kind != PartKind::DecimalSymbolsDecimal ||
            (*parts)[2].value().kind != PartKind::DecimalDigitsFraction ||
            compact_span.kind != PartKind::DecimalCompactCompact ||
            compact_str != "million") {
            std::cout << "Unexpected parts for fr 1.20 million" << std::endl;
            return 1;
        }

        // Digitless pattern ("mille")
        std::unique_ptr<Decimal> one = Decimal::from(1);
        std::u16string out16 = fmt->format_with_exponent_to_parts16(*one, 3, *parts).ok().value();
        if (out16 != u"mille" || parts->len() != 1 ||
            (*parts)[0].value().kind != PartKind::DecimalCompactCompact ||
            (*parts)[0].value().start != 0 || (*parts)[0].value().end != 5) {
            std::cout << "Unexpected parts for fr digitless mille" << std::endl;
            return 1;
        }

        // Invalid exponent returns CompactExponentError
        auto err_res = fmt->format_with_exponent_to_parts(*sig, 5, *parts);
        if (err_res.is_ok()) {
            std::cout << "Expected CompactExponentError for invalid exponent in format_with_exponent_to_parts"
                      << std::endl;
            return 1;
        }
    }

    return 0;
}
