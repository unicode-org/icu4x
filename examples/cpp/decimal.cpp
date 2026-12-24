// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#include <icu4x/DecimalFormatter.hpp>
#include <icu4x/Logger.hpp>
#include <icu4x/PartCategory.hpp>
#include <icu4x/PartKind.hpp>
#include <icu4x/PartSpan.hpp>
#include <icu4x/Parts.hpp>

#include <array>
#include <iostream>
#include <optional>
#include <string>
#include <string_view>

using namespace icu4x;

int main() {
    // For basic logging
    Logger::init_simple_logger();

    // Create a locale object representing Bangla
    std::unique_ptr<Locale> locale = Locale::from_string("bn").ok().value();

    std::cout << "Running test for locale " << locale->to_string() << std::endl;

    // Create a formatter object with the appropriate settings
    std::unique_ptr<DecimalFormatter> formatter = DecimalFormatter::create_with_grouping_strategy(
        *locale.get(), DecimalGroupingStrategy::Auto).ok().value();

    // Create a decimal representing the number 1,000,007
    std::unique_ptr<Decimal> decimal = Decimal::from(1000007);
    
    // Format it to a string
    std::string out = formatter->format(*decimal.get());
    
    // Report formatted value
    std::cout << "Formatted value is " << out << std::endl;
    if (out != "১০,০০,০০৭") {
        std::cout << "Output does not match expected output" << std::endl;
        return 1;
    }

    decimal->multiply_pow10(2);
    decimal->set_sign(DecimalSign::Negative);
    out = formatter->format(*decimal.get());
    std::cout << "Value x100 and negated is " << out << std::endl;
    if (out != "-১০,০০,০০,৭০০") {
        std::cout << "Output does not match expected output" << std::endl;
        return 1;
    }

    decimal = Decimal::from_double_with_round_trip_precision(100.01).ok().value();
    out = formatter->format(*decimal.get());
    std::cout << "Formatted float value is " << out << std::endl;
    if (out != "১০০.০১") {
        std::cout << "Output does not match expected output" << std::endl;
        return 1;
    }

    decimal->pad_end(-4);
    out = formatter->format(*decimal.get());
    std::cout << "Formatted left-padded float value is " << out << std::endl;
    if (out != "১০০.০১০০") {
        std::cout << "Output does not match expected output" << std::endl;
        return 1;
    }

    decimal->pad_start(4);
    out = formatter->format(*decimal.get());
    std::cout << "Formatted right-padded float value is " << out << std::endl;
    if (out != "০,১০০.০১০০") {
        std::cout << "Output does not match expected output" << std::endl;
        return 1;
    }

    decimal->set_max_position(3);
    out = formatter->format(*decimal.get());
    std::cout << "Formatted truncated float value is " << out << std::endl;
    if (out != "১০০.০১০০") {
        std::cout << "Output does not match expected output" << std::endl;
        return 1;
    }

    decimal = Decimal::from_double_with_lower_magnitude(100.0006, -2).ok().value();
    out = formatter->format(*decimal.get());
    std::cout << "Formatted float value from precision 2 is " << out << std::endl;
    if (out != "১০০.০০") {
        std::cout << "Output does not match expected output" << std::endl;
        return 1;
    }

    decimal = Decimal::from_double_with_significant_digits(100.0006, 5).ok().value();
    out = formatter->format(*decimal.get());
    std::cout << "Formatted float value with 5 digits is " << out << std::endl;
    if (out != "১০০.০০") {
        std::cout << "Output does not match expected output" << std::endl;
        return 1;
    }

    std::array<char32_t, 10> digits = {U'a', U'b', U'c', U'd', U'e', U'f', U'g', U'h', U'i', U'j'};

    formatter = DecimalFormatter::create_with_manual_data("+", "", "-", "", "/", "_", 4, 2, 4, digits, DecimalGroupingStrategy::Auto).ok().value();

    decimal = Decimal::from_double_with_round_trip_precision(123456.8901).ok().value();
    out = formatter->format(*decimal.get());
    std::cout << "Formatted float value for custom numeric system is " << out << std::endl;
    if (out != "bcdefg/ijab") {
        std::cout << "Output does not match expected output" << std::endl;
        return 1;
    }
    decimal = Decimal::from_double_with_round_trip_precision(123451234567.8901).ok().value();
    out = formatter->format(*decimal.get());
    std::cout << "Formatted float value for custom numeric system is " << out << std::endl;
    if (out != "bc_de_fb_cd_efgh/ijab") {
        std::cout << "Output does not match expected output" << std::endl;
        return 1;
    }

    locale = Locale::from_string("th-u-nu-thai").ok().value();
    std::cout << "Running test for locale " << locale->to_string() << std::endl;
    formatter = DecimalFormatter::create_with_grouping_strategy(
        *locale.get(), DecimalGroupingStrategy::Auto).ok().value();

    decimal = Decimal::from_double_with_round_trip_precision(123456.8901).ok().value();
    out = formatter->format(*decimal.get());
    std::cout << "Formatted value is " << out << std::endl;
    if (out != "๑๒๓,๔๕๖.๘๙๐๑") {
        std::cout << "Output does not match expected output" << std::endl;
        return 1;
    }

    // Test Decimal::equals
    std::unique_ptr<Decimal> dec_a = Decimal::from_double_with_round_trip_precision(123.45).ok().value();
    std::unique_ptr<Decimal> dec_b = Decimal::from_double_with_round_trip_precision(123.45).ok().value();
    std::unique_ptr<Decimal> dec_c = Decimal::from_double_with_round_trip_precision(123.46).ok().value();
    if (!dec_a->equals(*dec_b.get()) || dec_a->equals(*dec_c.get())) {
        std::cout << "Decimal::equals failed for non-zero comparison" << std::endl;
        return 1;
    }
    std::unique_ptr<Decimal> zero_pos = Decimal::from(0);
    std::unique_ptr<Decimal> zero_neg = Decimal::from(0);
    zero_neg->set_sign(DecimalSign::Negative);
    if (zero_pos->equals(*zero_neg.get())) {
        std::cout << "Decimal::equals failed for +0 vs -0 comparison" << std::endl;
        return 1;
    }

    // Test DecimalFormatter::format_to_parts and format_to_parts16 (Bangla digits: 3 UTF-8 bytes vs 1 UTF-16 code unit)
    {
        std::unique_ptr<Locale> bn = Locale::from_string("bn").ok().value();
        std::unique_ptr<DecimalFormatter> bn_fmt = DecimalFormatter::create_with_grouping_strategy(
            *bn.get(), DecimalGroupingStrategy::Auto).ok().value();
        std::unique_ptr<Decimal> dec = Decimal::from(-10000075);
        dec->multiply_pow10(-1);

        std::unique_ptr<Parts> parts = Parts::create();
        std::string out8 = bn_fmt->format_to_parts(*dec.get(), *parts);
        if (out8 != "-১০,০০,০০৭.৫") {
            std::cout << "Unexpected Decimal format_to_parts output: " << out8 << std::endl;
            return 1;
        }

        struct ExpectedPart8 {
            size_t start;
            size_t end;
            PartKind::Value kind;
            PartCategory::Value category;
            std::string_view text;
        };
        std::array<ExpectedPart8, 6> expected8 = {{
            {0, 1, PartKind::DecimalSymbolsMinusSign, PartCategory::DecimalSymbols, "-"},
            {1, 24, PartKind::DecimalDigitsInteger, PartCategory::DecimalDigits, "১০,০০,০০৭"},
            {7, 8, PartKind::DecimalSymbolsGroup, PartCategory::DecimalSymbols, ","},
            {14, 15, PartKind::DecimalSymbolsGroup, PartCategory::DecimalSymbols, ","},
            {24, 25, PartKind::DecimalSymbolsDecimal, PartCategory::DecimalSymbols, "."},
            {25, 28, PartKind::DecimalDigitsFraction, PartCategory::DecimalDigits, "৫"},
        }};
        if (parts->len() != expected8.size()) {
            std::cout << "Expected " << expected8.size() << " UTF-8 decimal parts, got " << parts->len() << std::endl;
            return 1;
        }
        for (size_t i = 0; i < expected8.size(); ++i) {
            PartSpan span = (*parts)[i].value();
            std::string_view slice(out8.data() + span.start, span.end - span.start);
            if (span.start != expected8[i].start || span.end != expected8[i].end ||
                span.kind != expected8[i].kind || span.kind.category() != expected8[i].category ||
                slice != expected8[i].text) {
                std::cout << "UTF-8 decimal part mismatch at " << i << ": (" << span.start << ".." << span.end << ", '" << slice << "')" << std::endl;
                return 1;
            }
        }

        std::u16string out16 = bn_fmt->format_to_parts16(*dec.get(), *parts);
        if (out16 != u"-১০,০০,০০৭.৫") {
            std::cout << "Unexpected Decimal format_to_parts16 output" << std::endl;
            return 1;
        }
        struct ExpectedPart16 {
            size_t start;
            size_t end;
            PartKind::Value kind;
            std::u16string_view text;
        };
        std::array<ExpectedPart16, 6> expected16 = {{
            {0, 1, PartKind::DecimalSymbolsMinusSign, u"-"},
            {1, 10, PartKind::DecimalDigitsInteger, u"১০,০০,০০৭"},
            {3, 4, PartKind::DecimalSymbolsGroup, u","},
            {6, 7, PartKind::DecimalSymbolsGroup, u","},
            {10, 11, PartKind::DecimalSymbolsDecimal, u"."},
            {11, 12, PartKind::DecimalDigitsFraction, u"৫"},
        }};
        if (parts->len() != expected16.size()) {
            std::cout << "Expected " << expected16.size() << " UTF-16 decimal parts, got " << parts->len() << std::endl;
            return 1;
        }
        for (size_t i = 0; i < expected16.size(); ++i) {
            PartSpan span = (*parts)[i].value();
            std::u16string_view slice(out16.data() + span.start, span.end - span.start);
            if (span.start != expected16[i].start || span.end != expected16[i].end ||
                span.kind != expected16[i].kind || slice != expected16[i].text) {
                std::cout << "UTF-16 decimal part mismatch at " << i << ": (" << span.start << ".." << span.end << ")" << std::endl;
                return 1;
            }
        }
    }

    return 0;
}
