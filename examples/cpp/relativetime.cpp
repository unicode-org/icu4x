// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#include <icu4x/Decimal.hpp>
#include <icu4x/DecimalSign.hpp>
#include <icu4x/Locale.hpp>
#include <icu4x/Logger.hpp>
#include <icu4x/PartCategory.hpp>
#include <icu4x/PartKind.hpp>
#include <icu4x/PartSpan.hpp>
#include <icu4x/Parts.hpp>
#include <icu4x/RelativeTimeFormatter.hpp>
#include <icu4x/RelativeTimeFormatterOptionsV1.hpp>
#include <icu4x/RelativeTimeNumeric.hpp>

#include <iostream>
#include <memory>
#include <optional>
#include <string>
#include <string_view>

using namespace icu4x;

int main() {
    Logger::init_simple_logger();
    std::unique_ptr<Locale> locale = Locale::from_string("en").ok().value();
    RelativeTimeFormatterOptionsV1 options = {
        /* .numeric = */ RelativeTimeNumeric::Auto,
        /* .grouping_strategy = */ std::nullopt,
    };
    std::unique_ptr<RelativeTimeFormatter> fmt =
        RelativeTimeFormatter::create_long_day(*locale, options).ok().value();

    // 1. `Numeric::Auto` relative literal (-1 -> "yesterday")
    std::unique_ptr<Decimal> minus_one = Decimal::from(-1);
    if (fmt->format(*minus_one) != "yesterday") {
        std::cout << "Unexpected format(-1): " << fmt->format(*minus_one) << std::endl;
        return 1;
    }

    // 2. `Numeric::Auto` with -0 -> "today"
    std::unique_ptr<Decimal> neg_zero = Decimal::from(0);
    neg_zero->set_sign(DecimalSign::Negative);
    if (fmt->format(*neg_zero) != "today") {
        std::cout << "Unexpected format(-0): " << fmt->format(*neg_zero) << std::endl;
        return 1;
    }

    // 2b. `Numeric::Always` with -0 -> "0 days ago"
    std::unique_ptr<RelativeTimeFormatter> fmt_always =
        RelativeTimeFormatter::create_long_day(*locale, {}).ok().value();
    if (fmt_always->format(*neg_zero) != "0 days ago") {
        std::cout << "Unexpected always format(-0): " << fmt_always->format(*neg_zero) << std::endl;
        return 1;
    }

    // 3. Grouped number (1234 -> "in 1,234 days")
    std::unique_ptr<Decimal> thousand = Decimal::from(1234);
    std::string out_grouped = fmt->format(*thousand);
    if (out_grouped != "in 1,234 days") {
        std::cout << "Unexpected format(1234): " << out_grouped << std::endl;
        return 1;
    }

    // 4. Bengali ("bn", narrow year)
    std::unique_ptr<Locale> bn = Locale::from_string("bn").ok().value();
    std::unique_ptr<RelativeTimeFormatter> bn_fmt =
        RelativeTimeFormatter::create_narrow_year(*bn, {}).ok().value();
    std::unique_ptr<Decimal> three = Decimal::from(3);
    if (bn_fmt->format(*three) != "৩ বছরে") {
        std::cout << "Unexpected Bengali output: " << bn_fmt->format(*three) << std::endl;
        return 1;
    }

    // 5. format_to_parts and format_to_parts16
    std::unique_ptr<Parts> parts = Parts::create();
    {
        std::string out_lit = fmt->format_to_parts(*minus_one, *parts);
        if (out_lit != "yesterday" || parts->len() != 1) {
            std::cout << "Unexpected relative literal parts: " << out_lit << " (len=" << parts->len() << ")" << std::endl;
            return 1;
        }
        PartSpan span = (*parts)[0].value();
        if (span.start != 0 || span.end != 9 ||
            span.kind != PartKind::RelativetimeLiteral ||
            span.kind.category() != PartCategory::Relativetime) {
            std::cout << "Unexpected relative literal span" << std::endl;
            return 1;
        }

        std::string out_num = fmt->format_to_parts(*thousand, *parts);
        if (out_num != "in 1,234 days" || parts->len() != 3) {
            std::cout << "Unexpected relative grouped parts: " << out_num << " (len=" << parts->len() << ")" << std::endl;
            return 1;
        }
        PartSpan s0 = (*parts)[0].value();
        PartSpan s1 = (*parts)[1].value();
        PartSpan s2 = (*parts)[2].value();
        if (s0.start != 3 || s0.end != 8 || s0.kind != PartKind::RelativetimeNumber ||
            s0.kind.category() != PartCategory::Relativetime ||
            std::string_view(out_num.data() + s0.start, s0.end - s0.start) != "1,234" ||
            s1.start != 3 || s1.end != 8 || s1.kind != PartKind::DecimalDigitsInteger ||
            std::string_view(out_num.data() + s1.start, s1.end - s1.start) != "1,234" ||
            s2.start != 4 || s2.end != 5 || s2.kind != PartKind::DecimalSymbolsGroup ||
            std::string_view(out_num.data() + s2.start, s2.end - s2.start) != ",") {
            std::cout << "Unexpected relative grouped spans" << std::endl;
            return 1;
        }

        // UTF-8 vs UTF-16 offsets on Bengali ("৩ বছরে")
        std::string bn8 = bn_fmt->format_to_parts(*three, *parts);
        if (bn8 != "৩ বছরে" || parts->len() != 2 ||
            (*parts)[0].value().start != 0 || (*parts)[0].value().end != 3 ||
            (*parts)[0].value().kind != PartKind::RelativetimeNumber ||
            (*parts)[1].value().start != 0 || (*parts)[1].value().end != 3 ||
            (*parts)[1].value().kind != PartKind::DecimalDigitsInteger) {
            std::cout << "Unexpected Bengali UTF-8 relative parts" << std::endl;
            return 1;
        }
        std::u16string bn16 = bn_fmt->format_to_parts16(*three, *parts);
        if (bn16 != u"৩ বছরে" || parts->len() != 2 ||
            (*parts)[0].value().start != 0 || (*parts)[0].value().end != 1 ||
            (*parts)[0].value().kind != PartKind::RelativetimeNumber ||
            (*parts)[1].value().start != 0 || (*parts)[1].value().end != 1 ||
            (*parts)[1].value().kind != PartKind::DecimalDigitsInteger) {
            std::cout << "Unexpected Bengali UTF-16 relative parts" << std::endl;
            return 1;
        }
    }

    std::cout << "RelativeTimeFormatter C++ test passed: " << out_grouped << std::endl;
    return 0;
}
