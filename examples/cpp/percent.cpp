// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#include <icu4x/Decimal.hpp>
#include <icu4x/DecimalGroupingStrategy.hpp>
#include <icu4x/Locale.hpp>
#include <icu4x/Logger.hpp>
#include <icu4x/PartCategory.hpp>
#include <icu4x/PartKind.hpp>
#include <icu4x/PartSpan.hpp>
#include <icu4x/Parts.hpp>
#include <icu4x/PercentDisplay.hpp>
#include <icu4x/PercentFormatter.hpp>
#include <icu4x/PercentFormatterOptionsV1.hpp>

#include <iostream>
#include <memory>
#include <optional>
#include <string>
#include <string_view>

using namespace icu4x;

int main() {
    Logger::init_simple_logger();
    std::unique_ptr<Locale> locale = Locale::from_string("en-US").ok().value();

    // 1. Standard percent formatting with default options
    {
        PercentFormatterOptionsV1 options = {};
        std::unique_ptr<PercentFormatter> fmt =
            PercentFormatter::create_v1(*locale, options).ok().value();

        std::unique_ptr<Decimal> value = Decimal::from_string("12345.67").ok().value();
        std::string out = fmt->format(*value);
        std::cout << "Formatted percent (standard): " << out << std::endl;
        if (out != "12,345.67%") {
            std::cout << "Unexpected output: " << out << std::endl;
            return 1;
        }
    }

    // 2. GroupingStrategy::Never + ExplicitSign
    {
        PercentFormatterOptionsV1 options = {};
        options.display = PercentDisplay::ExplicitSign;
        options.grouping_strategy = DecimalGroupingStrategy::Never;
        std::unique_ptr<PercentFormatter> fmt =
            PercentFormatter::create_v1(*locale, options).ok().value();

        std::unique_ptr<Decimal> value = Decimal::from_string("1234").ok().value();
        std::string out = fmt->format(*value);
        std::cout << "Formatted percent (explicit sign, no grouping): " << out << std::endl;
        if (out != "+1234%") {
            std::cout << "Unexpected output: " << out << std::endl;
            return 1;
        }
    }

    // 3. Approximate display + format_to_parts (UTF-8 and UTF-16)
    {
        PercentFormatterOptionsV1 options = {};
        options.display = PercentDisplay::Approximate;
        std::unique_ptr<PercentFormatter> fmt =
            PercentFormatter::create_v1(*locale, options).ok().value();

        std::unique_ptr<Decimal> value = Decimal::from_string("-12.5").ok().value();
        std::unique_ptr<Parts> parts = Parts::create();
        std::string out = fmt->format_to_parts(*value, *parts);
        std::cout << "Formatted percent (approximate): " << out << std::endl;
        if (out != "~-12.5%") {
            std::cout << "Unexpected output: " << out << std::endl;
            return 1;
        }

        bool saw_approx = false;
        bool saw_minus = false;
        bool saw_percent = false;
        for (size_t i = 0; i < parts->len(); ++i) {
            PartSpan span = (*parts)[i].value();
            std::string_view substr(out.data() + span.start, span.end - span.start);
            if (span.kind == PartKind::PercentApproximatelySign &&
                span.kind.category() == PartCategory::Percent && substr == "~") {
                saw_approx = true;
            }
            if (span.kind == PartKind::DecimalSymbolsMinusSign && substr == "-") {
                saw_minus = true;
            }
            if (span.kind == PartKind::PercentPercentSign &&
                span.kind.category() == PartCategory::Percent && substr == "%") {
                saw_percent = true;
            }
        }
        if (!saw_approx || !saw_minus || !saw_percent) {
            std::cout << "Missing expected percent parts in UTF-8 output" << std::endl;
            return 1;
        }

        std::u16string out16 = fmt->format_to_parts16(*value, *parts);
        if (out16 != u"~-12.5%") {
            std::cout << "Unexpected UTF-16 output" << std::endl;
            return 1;
        }
        bool saw_percent16 = false;
        for (size_t i = 0; i < parts->len(); ++i) {
            PartSpan span = (*parts)[i].value();
            std::u16string_view substr(out16.data() + span.start, span.end - span.start);
            if (span.kind == PartKind::PercentPercentSign && substr == u"%") {
                saw_percent16 = true;
            }
        }
        if (!saw_percent16) {
            std::cout << "Missing expected percentSign part in UTF-16 output" << std::endl;
            return 1;
        }
    }

    return 0;
}
