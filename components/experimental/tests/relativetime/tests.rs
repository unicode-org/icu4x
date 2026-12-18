// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use icu_experimental::relativetime::{
    RelativeTimeFormatter, RelativeTimeFormatterPreferences,
    input::Decimal,
    options::{GroupingStrategy, Numeric, RelativeTimeFormatterOptions},
};
use icu_locale_core::{extensions::unicode::value, locale};
use writeable::assert_writeable_eq;

macro_rules! generate_test {
    ($test_name: ident, $constructor: ident, $options: expr,
     [$(($en_time: literal, $en_expected: literal)),+ $(,)?],
     [$(($ar_time: literal, $ar_expected: literal)),+ $(,)?]) => {
        #[test]
        fn $test_name(){
            let mut options = RelativeTimeFormatterOptions::default();
            options.numeric = Some($options);
            let relative_time_formatter = RelativeTimeFormatter::$constructor(
                locale!("en").into(),
                options
            )
            .expect("locale should be present");

            $(
                let dec = Decimal::from($en_time);
                assert_writeable_eq!(
                    relative_time_formatter.format(&dec),
                    $en_expected
                );
            )+

            let relative_time_formatter = RelativeTimeFormatter::$constructor(
                locale!("ar-EG").into(),
                options
            )
            .expect("locale should be present");

            $(
                let dec = Decimal::from($ar_time);
                assert_writeable_eq!(
                    relative_time_formatter.format(&dec),
                    $ar_expected
                );
            )+
        }
    };
}
generate_test!(
    test_long_second_always,
    try_new_long_second,
    Numeric::Always,
    [
        (-10, "10 seconds ago"),
        (-2, "2 seconds ago"),
        (-1, "1 second ago"),
        (0, "in 0 seconds"),
        (1, "in 1 second"),
        (2, "in 2 seconds"),
        (10, "in 10 seconds")
    ],
    [
        (-10, "قبل ١٠ ثوانِ"),
        (-2, "قبل ثانيتين"),
        (-1, "قبل ثانية واحدة"),
        (0, "خلال ٠ ثانية"),
        (1, "خلال ثانية واحدة"),
        (2, "خلال ثانيتين"),
        (10, "خلال ١٠ ثوانٍ")
    ]
);
generate_test!(
    test_long_second_auto,
    try_new_long_second,
    Numeric::Auto,
    [
        (-10, "10 seconds ago"),
        (-2, "2 seconds ago"),
        (-1, "1 second ago"),
        (0, "now"),
        (1, "in 1 second"),
        (2, "in 2 seconds"),
        (10, "in 10 seconds")
    ],
    [
        (-10, "قبل ١٠ ثوانِ"),
        (-2, "قبل ثانيتين"),
        (-1, "قبل ثانية واحدة"),
        (0, "الآن"),
        (1, "خلال ثانية واحدة"),
        (2, "خلال ثانيتين"),
        (10, "خلال ١٠ ثوانٍ")
    ]
);
generate_test!(
    test_long_minute_always,
    try_new_long_minute,
    Numeric::Always,
    [
        (-10, "10 minutes ago"),
        (-2, "2 minutes ago"),
        (-1, "1 minute ago"),
        (0, "in 0 minutes"),
        (1, "in 1 minute"),
        (2, "in 2 minutes"),
        (10, "in 10 minutes")
    ],
    [
        (-10, "قبل ١٠ دقائق"),
        (-2, "قبل دقيقتين"),
        (-1, "قبل دقيقة واحدة"),
        (0, "خلال ٠ دقيقة"),
        (1, "خلال دقيقة واحدة"),
        (2, "خلال دقيقتين"),
        (10, "خلال ١٠ دقائق")
    ]
);
generate_test!(
    test_long_minute_auto,
    try_new_long_minute,
    Numeric::Auto,
    [
        (-10, "10 minutes ago"),
        (-2, "2 minutes ago"),
        (-1, "1 minute ago"),
        (0, "this minute"),
        (1, "in 1 minute"),
        (2, "in 2 minutes"),
        (10, "in 10 minutes")
    ],
    [
        (-10, "قبل ١٠ دقائق"),
        (-2, "قبل دقيقتين"),
        (-1, "قبل دقيقة واحدة"),
        (0, "هذه الدقيقة"),
        (1, "خلال دقيقة واحدة"),
        (2, "خلال دقيقتين"),
        (10, "خلال ١٠ دقائق")
    ]
);
generate_test!(
    test_long_hour_always,
    try_new_long_hour,
    Numeric::Always,
    [
        (-10, "10 hours ago"),
        (-2, "2 hours ago"),
        (-1, "1 hour ago"),
        (0, "in 0 hours"),
        (1, "in 1 hour"),
        (2, "in 2 hours"),
        (10, "in 10 hours")
    ],
    [
        (-10, "قبل ١٠ ساعات"),
        (-2, "قبل ساعتين"),
        (-1, "قبل ساعة واحدة"),
        (0, "خلال ٠ ساعة"),
        (1, "خلال ساعة واحدة"),
        (2, "خلال ساعتين"),
        (10, "خلال ١٠ ساعات")
    ]
);
generate_test!(
    test_long_hour_auto,
    try_new_long_hour,
    Numeric::Auto,
    [
        (-10, "10 hours ago"),
        (-2, "2 hours ago"),
        (-1, "1 hour ago"),
        (0, "this hour"),
        (1, "in 1 hour"),
        (2, "in 2 hours"),
        (10, "in 10 hours")
    ],
    [
        (-10, "قبل ١٠ ساعات"),
        (-2, "قبل ساعتين"),
        (-1, "قبل ساعة واحدة"),
        (0, "الساعة الحالية"),
        (1, "خلال ساعة واحدة"),
        (2, "خلال ساعتين"),
        (10, "خلال ١٠ ساعات")
    ]
);
generate_test!(
    test_long_day_always,
    try_new_long_day,
    Numeric::Always,
    [
        (-10, "10 days ago"),
        (-2, "2 days ago"),
        (-1, "1 day ago"),
        (0, "in 0 days"),
        (1, "in 1 day"),
        (2, "in 2 days"),
        (10, "in 10 days")
    ],
    [
        (-10, "قبل ١٠ أيام"),
        (-2, "قبل يومين"),
        (-1, "قبل يوم واحد"),
        (0, "خلال ٠ يوم"),
        (1, "خلال يوم واحد"),
        (2, "خلال يومين"),
        (10, "خلال ١٠ أيام")
    ]
);
generate_test!(
    test_long_day_auto,
    try_new_long_day,
    Numeric::Auto,
    [
        (-10, "10 days ago"),
        (-2, "2 days ago"),
        (-1, "yesterday"),
        (0, "today"),
        (1, "tomorrow"),
        (2, "in 2 days"),
        (10, "in 10 days")
    ],
    [
        (-10, "قبل ١٠ أيام"),
        (-2, "أول أمس"),
        (-1, "أمس"),
        (0, "اليوم"),
        (1, "غدًا"),
        (2, "بعد الغد"),
        (10, "خلال ١٠ أيام")
    ]
);
generate_test!(
    test_long_week_always,
    try_new_long_week,
    Numeric::Always,
    [
        (-10, "10 weeks ago"),
        (-2, "2 weeks ago"),
        (-1, "1 week ago"),
        (0, "in 0 weeks"),
        (1, "in 1 week"),
        (2, "in 2 weeks"),
        (10, "in 10 weeks")
    ],
    [
        (-10, "قبل ١٠ أسابيع"),
        (-2, "قبل أسبوعين"),
        (-1, "قبل أسبوع واحد"),
        (0, "خلال ٠ أسبوع"),
        (1, "خلال أسبوع واحد"),
        (2, "خلال أسبوعين"),
        (10, "خلال ١٠ أسابيع")
    ]
);
generate_test!(
    test_long_week_auto,
    try_new_long_week,
    Numeric::Auto,
    [
        (-10, "10 weeks ago"),
        (-2, "2 weeks ago"),
        (-1, "last week"),
        (0, "this week"),
        (1, "next week"),
        (2, "in 2 weeks"),
        (10, "in 10 weeks")
    ],
    [
        (-10, "قبل ١٠ أسابيع"),
        (-2, "قبل أسبوعين"),
        (-1, "الأسبوع الماضي"),
        (0, "هذا الأسبوع"),
        (1, "الأسبوع القادم"),
        (2, "خلال أسبوعين"),
        (10, "خلال ١٠ أسابيع")
    ]
);
generate_test!(
    test_long_month_always,
    try_new_long_month,
    Numeric::Always,
    [
        (-10, "10 months ago"),
        (-2, "2 months ago"),
        (-1, "1 month ago"),
        (0, "in 0 months"),
        (1, "in 1 month"),
        (2, "in 2 months"),
        (10, "in 10 months")
    ],
    [
        (-10, "قبل ١٠ أشهر"),
        (-2, "قبل شهرين"),
        (-1, "قبل شهر واحد"),
        (0, "خلال ٠ شهر"),
        (1, "خلال شهر واحد"),
        (2, "خلال شهرين"),
        (10, "خلال ١٠ أشهر")
    ]
);
generate_test!(
    test_long_month_auto,
    try_new_long_month,
    Numeric::Auto,
    [
        (-10, "10 months ago"),
        (-2, "2 months ago"),
        (-1, "last month"),
        (0, "this month"),
        (1, "next month"),
        (2, "in 2 months"),
        (10, "in 10 months")
    ],
    [
        (-10, "قبل ١٠ أشهر"),
        (-2, "قبل شهرين"),
        (-1, "الشهر الماضي"),
        (0, "هذا الشهر"),
        (1, "الشهر القادم"),
        (2, "خلال شهرين"),
        (10, "خلال ١٠ أشهر")
    ]
);
generate_test!(
    test_long_quarter_always,
    try_new_long_quarter,
    Numeric::Always,
    [
        (-10, "10 quarters ago"),
        (-2, "2 quarters ago"),
        (-1, "1 quarter ago"),
        (0, "in 0 quarters"),
        (1, "in 1 quarter"),
        (2, "in 2 quarters"),
        (10, "in 10 quarters")
    ],
    [
        (-10, "قبل ١٠ أرباع سنة"),
        (-2, "قبل ربعي سنة"),
        (-1, "قبل ربع سنة واحد"),
        (0, "خلال ٠ ربع سنة"),
        (1, "خلال ربع سنة واحد"),
        (2, "خلال ربعي سنة"),
        (10, "خلال ١٠ أرباع سنة")
    ]
);
generate_test!(
    test_long_quarter_auto,
    try_new_long_quarter,
    Numeric::Auto,
    [
        (-10, "10 quarters ago"),
        (-2, "2 quarters ago"),
        (-1, "last quarter"),
        (0, "this quarter"),
        (1, "next quarter"),
        (2, "in 2 quarters"),
        (10, "in 10 quarters")
    ],
    [
        (-10, "قبل ١٠ أرباع سنة"),
        (-2, "قبل ربعي سنة"),
        (-1, "الربع الأخير"),
        (0, "هذا الربع"),
        (1, "الربع القادم"),
        (2, "خلال ربعي سنة"),
        (10, "خلال ١٠ أرباع سنة")
    ]
);
generate_test!(
    test_long_year_always,
    try_new_long_year,
    Numeric::Always,
    [
        (-10, "10 years ago"),
        (-2, "2 years ago"),
        (-1, "1 year ago"),
        (0, "in 0 years"),
        (1, "in 1 year"),
        (2, "in 2 years"),
        (10, "in 10 years")
    ],
    [
        (-10, "قبل ١٠ سنوات"),
        (-2, "قبل سنتين"),
        (-1, "قبل سنة واحدة"),
        (0, "خلال ٠ سنة"),
        (1, "خلال سنة واحدة"),
        (2, "خلال سنتين"),
        (10, "خلال ١٠ سنوات")
    ]
);
generate_test!(
    test_long_year_auto,
    try_new_long_year,
    Numeric::Auto,
    [
        (-10, "10 years ago"),
        (-2, "2 years ago"),
        (-1, "last year"),
        (0, "this year"),
        (1, "next year"),
        (2, "in 2 years"),
        (10, "in 10 years")
    ],
    [
        (-10, "قبل ١٠ سنوات"),
        (-2, "قبل سنتين"),
        (-1, "السنة الماضية"),
        (0, "السنة الحالية"),
        (1, "السنة القادمة"),
        (2, "خلال سنتين"),
        (10, "خلال ١٠ سنوات")
    ]
);
generate_test!(
    test_short_second_always,
    try_new_short_second,
    Numeric::Always,
    [
        (-10, "10 sec. ago"),
        (-2, "2 sec. ago"),
        (-1, "1 sec. ago"),
        (0, "in 0 sec."),
        (1, "in 1 sec."),
        (2, "in 2 sec."),
        (10, "in 10 sec.")
    ],
    [
        (-10, "قبل ١٠ ثوانٍ"),
        (-2, "قبل ثانيتين"),
        (-1, "قبل ثانية واحدة"),
        (0, "خلال ٠ ثانية"),
        (1, "خلال ثانية واحدة"),
        (2, "خلال ثانيتين"),
        (10, "خلال ١٠ ثوانٍ")
    ]
);
generate_test!(
    test_short_second_auto,
    try_new_short_second,
    Numeric::Auto,
    [
        (-10, "10 sec. ago"),
        (-2, "2 sec. ago"),
        (-1, "1 sec. ago"),
        (0, "now"),
        (1, "in 1 sec."),
        (2, "in 2 sec."),
        (10, "in 10 sec.")
    ],
    [
        (-10, "قبل ١٠ ثوانٍ"),
        (-2, "قبل ثانيتين"),
        (-1, "قبل ثانية واحدة"),
        (0, "الآن"),
        (1, "خلال ثانية واحدة"),
        (2, "خلال ثانيتين"),
        (10, "خلال ١٠ ثوانٍ")
    ]
);
generate_test!(
    test_short_minute_always,
    try_new_short_minute,
    Numeric::Always,
    [
        (-10, "10 min. ago"),
        (-2, "2 min. ago"),
        (-1, "1 min. ago"),
        (0, "in 0 min."),
        (1, "in 1 min."),
        (2, "in 2 min."),
        (10, "in 10 min.")
    ],
    [
        (-10, "قبل ١٠ دقائق"),
        (-2, "قبل دقيقتين"),
        (-1, "قبل دقيقة واحدة"),
        (0, "خلال ٠ دقيقة"),
        (1, "خلال دقيقة واحدة"),
        (2, "خلال دقيقتين"),
        (10, "خلال ١٠ دقائق")
    ]
);
generate_test!(
    test_short_minute_auto,
    try_new_short_minute,
    Numeric::Auto,
    [
        (-10, "10 min. ago"),
        (-2, "2 min. ago"),
        (-1, "1 min. ago"),
        (0, "this minute"),
        (1, "in 1 min."),
        (2, "in 2 min."),
        (10, "in 10 min.")
    ],
    [
        (-10, "قبل ١٠ دقائق"),
        (-2, "قبل دقيقتين"),
        (-1, "قبل دقيقة واحدة"),
        (0, "هذه الدقيقة"),
        (1, "خلال دقيقة واحدة"),
        (2, "خلال دقيقتين"),
        (10, "خلال ١٠ دقائق")
    ]
);
generate_test!(
    test_short_hour_always,
    try_new_short_hour,
    Numeric::Always,
    [
        (-10, "10 hr. ago"),
        (-2, "2 hr. ago"),
        (-1, "1 hr. ago"),
        (0, "in 0 hr."),
        (1, "in 1 hr."),
        (2, "in 2 hr."),
        (10, "in 10 hr.")
    ],
    [
        (-10, "قبل ١٠ ساعات"),
        (-2, "قبل ساعتين"),
        (-1, "قبل ساعة واحدة"),
        (0, "خلال ٠ ساعة"),
        (1, "خلال ساعة واحدة"),
        (2, "خلال ساعتين"),
        (10, "خلال ١٠ ساعات")
    ]
);
generate_test!(
    test_short_hour_auto,
    try_new_short_hour,
    Numeric::Auto,
    [
        (-10, "10 hr. ago"),
        (-2, "2 hr. ago"),
        (-1, "1 hr. ago"),
        (0, "this hour"),
        (1, "in 1 hr."),
        (2, "in 2 hr."),
        (10, "in 10 hr.")
    ],
    [
        (-10, "قبل ١٠ ساعات"),
        (-2, "قبل ساعتين"),
        (-1, "قبل ساعة واحدة"),
        (0, "الساعة الحالية"),
        (1, "خلال ساعة واحدة"),
        (2, "خلال ساعتين"),
        (10, "خلال ١٠ ساعات")
    ]
);
generate_test!(
    test_short_day_always,
    try_new_short_day,
    Numeric::Always,
    [
        (-10, "10 days ago"),
        (-2, "2 days ago"),
        (-1, "1 day ago"),
        (0, "in 0 days"),
        (1, "in 1 day"),
        (2, "in 2 days"),
        (10, "in 10 days")
    ],
    [
        (-10, "قبل ١٠ أيام"),
        (-2, "قبل يومين"),
        (-1, "قبل يوم واحد"),
        (0, "خلال ٠ يوم"),
        (1, "خلال يوم واحد"),
        (2, "خلال يومين"),
        (10, "خلال ١٠ أيام")
    ]
);
generate_test!(
    test_short_day_auto,
    try_new_short_day,
    Numeric::Auto,
    [
        (-10, "10 days ago"),
        (-2, "2 days ago"),
        (-1, "yesterday"),
        (0, "today"),
        (1, "tomorrow"),
        (2, "in 2 days"),
        (10, "in 10 days")
    ],
    [
        (-10, "قبل ١٠ أيام"),
        (-2, "أول أمس"),
        (-1, "أمس"),
        (0, "اليوم"),
        (1, "غدًا"),
        (2, "بعد الغد"),
        (10, "خلال ١٠ أيام")
    ]
);
generate_test!(
    test_short_week_always,
    try_new_short_week,
    Numeric::Always,
    [
        (-10, "10 wk. ago"),
        (-2, "2 wk. ago"),
        (-1, "1 wk. ago"),
        (0, "in 0 wk."),
        (1, "in 1 wk."),
        (2, "in 2 wk."),
        (10, "in 10 wk.")
    ],
    [
        (-10, "قبل ١٠ أسابيع"),
        (-2, "قبل أسبوعين"),
        (-1, "قبل أسبوع واحد"),
        (0, "خلال ٠ أسبوع"),
        (1, "خلال أسبوع واحد"),
        (2, "خلال ٢ أسبوعين"),
        (10, "خلال ١٠ أسابيع")
    ]
);
generate_test!(
    test_short_week_auto,
    try_new_short_week,
    Numeric::Auto,
    [
        (-10, "10 wk. ago"),
        (-2, "2 wk. ago"),
        (-1, "last wk."),
        (0, "this wk."),
        (1, "next wk."),
        (2, "in 2 wk."),
        (10, "in 10 wk.")
    ],
    [
        (-10, "قبل ١٠ أسابيع"),
        (-2, "قبل أسبوعين"),
        (-1, "الأسبوع الماضي"),
        (0, "هذا الأسبوع"),
        (1, "الأسبوع القادم"),
        (2, "خلال ٢ أسبوعين"),
        (10, "خلال ١٠ أسابيع")
    ]
);
generate_test!(
    test_short_month_always,
    try_new_short_month,
    Numeric::Always,
    [
        (-10, "10 mo. ago"),
        (-2, "2 mo. ago"),
        (-1, "1 mo. ago"),
        (0, "in 0 mo."),
        (1, "in 1 mo."),
        (2, "in 2 mo."),
        (10, "in 10 mo.")
    ],
    [
        (-10, "خلال ١٠ أشهر"),
        (-2, "قبل شهرين"),
        (-1, "قبل شهر واحد"),
        (0, "خلال ٠ شهر"),
        (1, "خلال شهر واحد"),
        (2, "خلال شهرين"),
        (10, "خلال ١٠ أشهر")
    ]
);
generate_test!(
    test_short_month_auto,
    try_new_short_month,
    Numeric::Auto,
    [
        (-10, "10 mo. ago"),
        (-2, "2 mo. ago"),
        (-1, "last mo."),
        (0, "this mo."),
        (1, "next mo."),
        (2, "in 2 mo."),
        (10, "in 10 mo.")
    ],
    [
        (-10, "خلال ١٠ أشهر"),
        (-2, "قبل شهرين"),
        (-1, "الشهر الماضي"),
        (0, "هذا الشهر"),
        (1, "الشهر القادم"),
        (2, "خلال شهرين"),
        (10, "خلال ١٠ أشهر")
    ]
);
generate_test!(
    test_short_quarter_always,
    try_new_short_quarter,
    Numeric::Always,
    [
        (-10, "10 qtrs. ago"),
        (-2, "2 qtrs. ago"),
        (-1, "1 qtr. ago"),
        (0, "in 0 qtrs."),
        (1, "in 1 qtr."),
        (2, "in 2 qtrs."),
        (10, "in 10 qtrs.")
    ],
    [
        (-10, "قبل ١٠ أرباع سنة"),
        (-2, "قبل ربعي سنة"),
        (-1, "قبل ربع سنة واحد"),
        (0, "خلال ٠ ربع سنة"),
        (1, "خلال ربع سنة واحد"),
        (2, "خلال ربعي سنة"),
        (10, "خلال ١٠ أرباع سنة")
    ]
);
generate_test!(
    test_short_quarter_auto,
    try_new_short_quarter,
    Numeric::Auto,
    [
        (-10, "10 qtrs. ago"),
        (-2, "2 qtrs. ago"),
        (-1, "last qtr."),
        (0, "this qtr."),
        (1, "next qtr."),
        (2, "in 2 qtrs."),
        (10, "in 10 qtrs.")
    ],
    [
        (-10, "قبل ١٠ أرباع سنة"),
        (-2, "قبل ربعي سنة"),
        (-1, "الربع الأخير"),
        (0, "هذا الربع"),
        (1, "الربع القادم"),
        (2, "خلال ربعي سنة"),
        (10, "خلال ١٠ أرباع سنة")
    ]
);
generate_test!(
    test_short_year_always,
    try_new_short_year,
    Numeric::Always,
    [
        (-10, "10 yr. ago"),
        (-2, "2 yr. ago"),
        (-1, "1 yr. ago"),
        (0, "in 0 yr."),
        (1, "in 1 yr."),
        (2, "in 2 yr."),
        (10, "in 10 yr.")
    ],
    [
        (-10, "قبل ١٠ سنوات"),
        (-2, "قبل سنتين"),
        (-1, "قبل سنة واحدة"),
        (0, "خلال ٠ سنة"),
        (1, "خلال سنة واحدة"),
        (2, "خلال سنتين"),
        (10, "خلال ١٠ سنوات")
    ]
);
generate_test!(
    test_short_year_auto,
    try_new_short_year,
    Numeric::Auto,
    [
        (-10, "10 yr. ago"),
        (-2, "2 yr. ago"),
        (-1, "last yr."),
        (0, "this yr."),
        (1, "next yr."),
        (2, "in 2 yr."),
        (10, "in 10 yr.")
    ],
    [
        (-10, "قبل ١٠ سنوات"),
        (-2, "قبل سنتين"),
        (-1, "السنة الماضية"),
        (0, "السنة الحالية"),
        (1, "السنة القادمة"),
        (2, "خلال سنتين"),
        (10, "خلال ١٠ سنوات")
    ]
);
generate_test!(
    test_narrow_second_always,
    try_new_narrow_second,
    Numeric::Always,
    [
        (-10, "10s ago"),
        (-2, "2s ago"),
        (-1, "1s ago"),
        (0, "in 0s"),
        (1, "in 1s"),
        (2, "in 2s"),
        (10, "in 10s")
    ],
    [
        (-10, "قبل ١٠ ثوانٍ"),
        (-2, "قبل ثانيتين"),
        (-1, "قبل ثانية واحدة"),
        (0, "خلال ٠ ثانية"),
        (1, "خلال ثانية واحدة"),
        (2, "خلال ثانيتين"),
        (10, "خلال ١٠ ثوانٍ")
    ]
);
generate_test!(
    test_narrow_second_auto,
    try_new_narrow_second,
    Numeric::Auto,
    [
        (-10, "10s ago"),
        (-2, "2s ago"),
        (-1, "1s ago"),
        (0, "now"),
        (1, "in 1s"),
        (2, "in 2s"),
        (10, "in 10s")
    ],
    [
        (-10, "قبل ١٠ ثوانٍ"),
        (-2, "قبل ثانيتين"),
        (-1, "قبل ثانية واحدة"),
        (0, "الآن"),
        (1, "خلال ثانية واحدة"),
        (2, "خلال ثانيتين"),
        (10, "خلال ١٠ ثوانٍ")
    ]
);
generate_test!(
    test_narrow_minute_always,
    try_new_narrow_minute,
    Numeric::Always,
    [
        (-10, "10m ago"),
        (-2, "2m ago"),
        (-1, "1m ago"),
        (0, "in 0m"),
        (1, "in 1m"),
        (2, "in 2m"),
        (10, "in 10m")
    ],
    [
        (-10, "قبل ١٠ دقائق"),
        (-2, "قبل دقيقتين"),
        (-1, "قبل دقيقة واحدة"),
        (0, "خلال ٠ دقيقة"),
        (1, "خلال دقيقة واحدة"),
        (2, "خلال دقيقتين"),
        (10, "خلال ١٠ دقائق")
    ]
);
generate_test!(
    test_narrow_minute_auto,
    try_new_narrow_minute,
    Numeric::Auto,
    [
        (-10, "10m ago"),
        (-2, "2m ago"),
        (-1, "1m ago"),
        (0, "this minute"),
        (1, "in 1m"),
        (2, "in 2m"),
        (10, "in 10m")
    ],
    [
        (-10, "قبل ١٠ دقائق"),
        (-2, "قبل دقيقتين"),
        (-1, "قبل دقيقة واحدة"),
        (0, "هذه الدقيقة"),
        (1, "خلال دقيقة واحدة"),
        (2, "خلال دقيقتين"),
        (10, "خلال ١٠ دقائق")
    ]
);
generate_test!(
    test_narrow_hour_always,
    try_new_narrow_hour,
    Numeric::Always,
    [
        (-10, "10h ago"),
        (-2, "2h ago"),
        (-1, "1h ago"),
        (0, "in 0h"),
        (1, "in 1h"),
        (2, "in 2h"),
        (10, "in 10h")
    ],
    [
        (-10, "قبل ١٠ ساعات"),
        (-2, "قبل ساعتين"),
        (-1, "قبل ساعة واحدة"),
        (0, "خلال ٠ ساعة"),
        (1, "خلال ساعة واحدة"),
        (2, "خلال ساعتين"),
        (10, "خلال ١٠ ساعات")
    ]
);
generate_test!(
    test_narrow_hour_auto,
    try_new_narrow_hour,
    Numeric::Auto,
    [
        (-10, "10h ago"),
        (-2, "2h ago"),
        (-1, "1h ago"),
        (0, "this hour"),
        (1, "in 1h"),
        (2, "in 2h"),
        (10, "in 10h")
    ],
    [
        (-10, "قبل ١٠ ساعات"),
        (-2, "قبل ساعتين"),
        (-1, "قبل ساعة واحدة"),
        (0, "الساعة الحالية"),
        (1, "خلال ساعة واحدة"),
        (2, "خلال ساعتين"),
        (10, "خلال ١٠ ساعات")
    ]
);
generate_test!(
    test_narrow_day_always,
    try_new_narrow_day,
    Numeric::Always,
    [
        (-10, "10d ago"),
        (-2, "2d ago"),
        (-1, "1d ago"),
        (0, "in 0d"),
        (1, "in 1d"),
        (2, "in 2d"),
        (10, "in 10d")
    ],
    [
        (-10, "قبل ١٠ أيام"),
        (-2, "قبل يومين"),
        (-1, "قبل يوم واحد"),
        (0, "خلال ٠ يوم"),
        (1, "خلال يوم واحد"),
        (2, "خلال يومين"),
        (10, "خلال ١٠ أيام")
    ]
);
generate_test!(
    test_narrow_day_auto,
    try_new_narrow_day,
    Numeric::Auto,
    [
        (-10, "10d ago"),
        (-2, "2d ago"),
        (-1, "yesterday"),
        (0, "today"),
        (1, "tomorrow"),
        (2, "in 2d"),
        (10, "in 10d")
    ],
    [
        (-10, "قبل ١٠ أيام"),
        (-2, "أول أمس"),
        (-1, "أمس"),
        (0, "اليوم"),
        (1, "غدًا"),
        (2, "بعد الغد"),
        (10, "خلال ١٠ أيام")
    ]
);
generate_test!(
    test_narrow_week_always,
    try_new_narrow_week,
    Numeric::Always,
    [
        (-10, "10w ago"),
        (-2, "2w ago"),
        (-1, "1w ago"),
        (0, "in 0w"),
        (1, "in 1w"),
        (2, "in 2w"),
        (10, "in 10w")
    ],
    [
        (-10, "قبل ١٠ أسابيع"),
        (-2, "قبل أسبوعين"),
        (-1, "قبل أسبوع واحد"),
        (0, "خلال ٠ أسبوع"),
        (1, "خلال أسبوع واحد"),
        (2, "خلال أسبوعين"),
        (10, "خلال ١٠ أسابيع")
    ]
);
generate_test!(
    test_narrow_week_auto,
    try_new_narrow_week,
    Numeric::Auto,
    [
        (-10, "10w ago"),
        (-2, "2w ago"),
        (-1, "last wk."),
        (0, "this wk."),
        (1, "next wk."),
        (2, "in 2w"),
        (10, "in 10w")
    ],
    [
        (-10, "قبل ١٠ أسابيع"),
        (-2, "قبل أسبوعين"),
        (-1, "الأسبوع الماضي"),
        (0, "هذا الأسبوع"),
        (1, "الأسبوع القادم"),
        (2, "خلال أسبوعين"),
        (10, "خلال ١٠ أسابيع")
    ]
);
generate_test!(
    test_narrow_month_always,
    try_new_narrow_month,
    Numeric::Always,
    [
        (-10, "10mo ago"),
        (-2, "2mo ago"),
        (-1, "1mo ago"),
        (0, "in 0mo"),
        (1, "in 1mo"),
        (2, "in 2mo"),
        (10, "in 10mo")
    ],
    [
        (-10, "قبل ١٠ أشهر"),
        (-2, "قبل شهرين"),
        (-1, "قبل شهر واحد"),
        (0, "خلال ٠ شهر"),
        (1, "خلال شهر واحد"),
        (2, "خلال شهرين"),
        (10, "خلال ١٠ أشهر")
    ]
);
generate_test!(
    test_narrow_month_auto,
    try_new_narrow_month,
    Numeric::Auto,
    [
        (-10, "10mo ago"),
        (-2, "2mo ago"),
        (-1, "last mo."),
        (0, "this mo."),
        (1, "next mo."),
        (2, "in 2mo"),
        (10, "in 10mo")
    ],
    [
        (-10, "قبل ١٠ أشهر"),
        (-2, "قبل شهرين"),
        (-1, "الشهر الماضي"),
        (0, "هذا الشهر"),
        (1, "الشهر القادم"),
        (2, "خلال شهرين"),
        (10, "خلال ١٠ أشهر")
    ]
);
generate_test!(
    test_narrow_quarter_always,
    try_new_narrow_quarter,
    Numeric::Always,
    [
        (-10, "10q ago"),
        (-2, "2q ago"),
        (-1, "1q ago"),
        (0, "in 0q"),
        (1, "in 1q"),
        (2, "in 2q"),
        (10, "in 10q")
    ],
    [
        (-10, "قبل ١٠ أرباع سنة"),
        (-2, "قبل ربعي سنة"),
        (-1, "قبل ربع سنة واحد"),
        (0, "خلال ٠ ربع سنة"),
        (1, "خلال ربع سنة واحد"),
        (2, "خلال ربعي سنة"),
        (10, "خلال ١٠ أرباع سنة")
    ]
);
generate_test!(
    test_narrow_quarter_auto,
    try_new_narrow_quarter,
    Numeric::Auto,
    [
        (-10, "10q ago"),
        (-2, "2q ago"),
        (-1, "last qtr."),
        (0, "this qtr."),
        (1, "next qtr."),
        (2, "in 2q"),
        (10, "in 10q")
    ],
    [
        (-10, "قبل ١٠ أرباع سنة"),
        (-2, "قبل ربعي سنة"),
        (-1, "الربع الأخير"),
        (0, "هذا الربع"),
        (1, "الربع القادم"),
        (2, "خلال ربعي سنة"),
        (10, "خلال ١٠ أرباع سنة")
    ]
);
generate_test!(
    test_narrow_year_always,
    try_new_narrow_year,
    Numeric::Always,
    [
        (-10, "10y ago"),
        (-2, "2y ago"),
        (-1, "1y ago"),
        (0, "in 0y"),
        (1, "in 1y"),
        (2, "in 2y"),
        (10, "in 10y")
    ],
    [
        (-10, "قبل ١٠ سنوات"),
        (-2, "قبل سنتين"),
        (-1, "قبل سنة واحدة"),
        (0, "خلال ٠ سنة"),
        (1, "خلال سنة واحدة"),
        (2, "خلال سنتين"),
        (10, "خلال ١٠ سنوات")
    ]
);
generate_test!(
    test_narrow_year_auto,
    try_new_narrow_year,
    Numeric::Auto,
    [
        (-10, "10y ago"),
        (-2, "2y ago"),
        (-1, "last yr."),
        (0, "this yr."),
        (1, "next yr."),
        (2, "in 2y"),
        (10, "in 10y")
    ],
    [
        (-10, "قبل ١٠ سنوات"),
        (-2, "قبل سنتين"),
        (-1, "السنة الماضية"),
        (0, "السنة الحالية"),
        (1, "السنة القادمة"),
        (2, "خلال سنتين"),
        (10, "خلال ١٠ سنوات")
    ]
);

#[test]
fn test_numbering_system_latn() {
    let mut prefs = RelativeTimeFormatterPreferences::from(locale!("bn"));
    let options = RelativeTimeFormatterOptions::default();
    let formatter_bn = RelativeTimeFormatter::try_new_long_day(prefs, options).unwrap();
    prefs.numbering_system = Some(value!("latn").try_into().unwrap());
    let formatter_bn_latn = RelativeTimeFormatter::try_new_long_day(prefs, options).unwrap();
    let dec = 55.into();
    assert_writeable_eq!(formatter_bn.format(&dec), "৫৫ দিনের মধ্যে");
    assert_writeable_eq!(formatter_bn_latn.format(&dec), "55 দিনের মধ্যে");
}

#[test]
fn test_format_to_string() {
    let mut options = RelativeTimeFormatterOptions::default();
    options.numeric = Some(Numeric::Auto);
    let formatter = RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options).unwrap();

    assert_eq!(formatter.format_to_string(&0.into()), "today");
    assert_eq!(formatter.format_to_string(&(-1).into()), "yesterday");
    assert_eq!(formatter.format_to_string(&5.into()), "in 5 days");
}

#[test]
fn test_options_and_grouping_strategy() {
    let formatter_default = RelativeTimeFormatter::try_new_long_day(
        locale!("en").into(),
        RelativeTimeFormatterOptions::default(),
    )
    .unwrap();
    let d1500 = 1500.into();
    let d15000 = 15000.into();
    let d1 = 1.into();
    assert_writeable_eq!(formatter_default.format(&d1500), "in 1,500 days");

    let mut options_min2 = RelativeTimeFormatterOptions::default();
    options_min2.grouping_strategy = Some(GroupingStrategy::Min2);
    let formatter_min2 =
        RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options_min2).unwrap();
    assert_writeable_eq!(formatter_min2.format(&d1500), "in 1500 days");
    assert_writeable_eq!(formatter_min2.format(&d15000), "in 15,000 days");

    let mut options_never = RelativeTimeFormatterOptions::default();
    options_never.numeric = Some(Numeric::Auto);
    options_never.grouping_strategy = Some(GroupingStrategy::Never);
    let formatter_never =
        RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options_never).unwrap();
    assert_writeable_eq!(formatter_never.format(&d1), "tomorrow");
    assert_writeable_eq!(formatter_never.format(&d15000), "in 15000 days");
}

#[test]
fn test_write_to_parts() {
    use icu_experimental::relativetime::parts;
    use writeable::assert_writeable_parts_eq;

    assert_eq!(parts::LITERAL.category, "datetimeRelative");
    assert_eq!(parts::LITERAL.value, "literal");
    assert_eq!(parts::NUMBER.category, "datetimeRelative");
    assert_eq!(parts::NUMBER.value, "number");

    let mut options = RelativeTimeFormatterOptions::default();
    options.numeric = Some(Numeric::Auto);

    let formatter_en =
        RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options).unwrap();

    // Non-numeric relative literal ("yesterday")
    let minus_one = (-1).into();
    assert_writeable_parts_eq!(
        formatter_en.format(&minus_one),
        "yesterday",
        [(0, 9, parts::LITERAL)]
    );

    // Numeric interpolated pattern with prefix and suffix ("in 5 days")
    let five = 5.into();
    assert_writeable_parts_eq!(
        formatter_en.format(&five),
        "in 5 days",
        [(3, 4, icu_decimal::parts::INTEGER), (3, 4, parts::NUMBER),]
    );

    // Numeric interpolated pattern with group and fraction ("1,234.5 days ago")
    let dec: Decimal = "-1234.5".parse().unwrap();
    assert_writeable_parts_eq!(
        formatter_en.format(&dec),
        "1,234.5 days ago",
        [
            (0, 7, parts::NUMBER),
            (0, 5, icu_decimal::parts::INTEGER),
            (1, 2, icu_decimal::parts::GROUP),
            (5, 6, icu_decimal::parts::DECIMAL),
            (6, 7, icu_decimal::parts::FRACTION),
        ]
    );

    // Numeric::Always for 0 ("in 0 days")
    let formatter_en_always = RelativeTimeFormatter::try_new_long_day(
        locale!("en").into(),
        RelativeTimeFormatterOptions::default(),
    )
    .unwrap();
    let zero = 0.into();
    assert_writeable_parts_eq!(
        formatter_en_always.format(&zero),
        "in 0 days",
        [(3, 4, icu_decimal::parts::INTEGER), (3, 4, parts::NUMBER),]
    );

    // GroupingStrategy::Min2 omits group separator for 4 digits ("in 1500 days")
    let mut options_min2 = RelativeTimeFormatterOptions::default();
    options_min2.grouping_strategy = Some(GroupingStrategy::Min2);
    let formatter_en_min2 =
        RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options_min2).unwrap();
    let d1500 = 1500.into();
    assert_writeable_parts_eq!(
        formatter_en_min2.format(&d1500),
        "in 1500 days",
        [(3, 7, icu_decimal::parts::INTEGER), (3, 7, parts::NUMBER),]
    );

    // Placeholder-less pattern emits no parts (Arabic 1 year ago: "قبل سنة واحدة")
    let formatter_ar = RelativeTimeFormatter::try_new_long_year(
        locale!("ar").into(),
        RelativeTimeFormatterOptions::default(),
    )
    .unwrap();
    let ar_expected = "قبل سنة واحدة";
    assert_writeable_parts_eq!(formatter_ar.format(&minus_one), ar_expected, []);

    // Non-Latin digits and UTF-8 literal suffix (Bengali: "৫৫ দিনের মধ্যে")
    let formatter_bn = RelativeTimeFormatter::try_new_long_day(
        locale!("bn").into(),
        RelativeTimeFormatterOptions::default(),
    )
    .unwrap();
    let fifty_five = 55.into();
    let bn_expected = "৫৫ দিনের মধ্যে";
    let bn_num_len = "৫৫".len();
    assert_writeable_parts_eq!(
        formatter_bn.format(&fifty_five),
        bn_expected,
        [
            (0, bn_num_len, icu_decimal::parts::INTEGER),
            (0, bn_num_len, parts::NUMBER),
        ]
    );
}

#[test]
fn test_negative_zero_and_trailing_zeros() {
    use icu_experimental::relativetime::parts;
    use writeable::assert_writeable_parts_eq;

    let mut options_auto = RelativeTimeFormatterOptions::default();
    options_auto.numeric = Some(Numeric::Auto);
    let day_auto =
        RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options_auto).unwrap();
    let day_always = RelativeTimeFormatter::try_new_long_day(
        locale!("en").into(),
        RelativeTimeFormatterOptions::default(),
    )
    .unwrap();
    let second_auto =
        RelativeTimeFormatter::try_new_long_second(locale!("en").into(), options_auto).unwrap();
    let second_always = RelativeTimeFormatter::try_new_long_second(
        locale!("en").into(),
        RelativeTimeFormatterOptions::default(),
    )
    .unwrap();

    // Case 1: +0 and -0 with Numeric::Auto when a <relative type="0"> entry exists.
    // Per ECMA-402 PartitionRelativeTimePattern, ToString(-0) is "0", so -0 matches type="0".
    let zero = 0.into();
    let neg_zero: Decimal = "-0".parse().unwrap();
    assert_writeable_eq!(day_auto.format(&zero), "today");
    assert_writeable_eq!(day_auto.format(&neg_zero), "today");
    assert_writeable_parts_eq!(
        day_auto.format(&neg_zero),
        "today",
        [(0, 5, parts::LITERAL)]
    );
    assert_writeable_eq!(second_auto.format(&zero), "now");
    assert_writeable_eq!(second_auto.format(&neg_zero), "now");
    assert_writeable_parts_eq!(
        second_auto.format(&neg_zero),
        "now",
        [(0, 3, parts::LITERAL)]
    );

    // Case 3: +0 and -0 with Numeric::Always use future ("in 0 ...") and past ("0 ... ago").
    assert_writeable_eq!(day_always.format(&zero), "in 0 days");
    assert_writeable_eq!(day_always.format(&neg_zero), "0 days ago");
    assert_writeable_eq!(second_always.format(&zero), "in 0 seconds");
    assert_writeable_eq!(second_always.format(&neg_zero), "0 seconds ago");

    // 1.0 with trailing fractional zero does not match integer 1 ("tomorrow").
    let one = 1.into();
    let one_point_zero: Decimal = "1.0".parse().unwrap();
    assert_writeable_eq!(day_auto.format(&one), "tomorrow");
    assert_writeable_eq!(day_auto.format(&one_point_zero), "in 1.0 days");
}

#[test]
fn test_negative_zero_auto_without_zero_relative() {
    use icu_decimal::provider::{DecimalDigitsV1, DecimalSymbolsV1};
    use icu_experimental::relativetime::provider::{RelativetimeDayLongV1, RelativetimeDayShortV1};
    use icu_plurals::provider::PluralsCardinalV1;
    use icu_provider::prelude::*;
    use zerovec::VarZeroVec;

    struct NoZeroRelativeProvider;

    impl DataProvider<PluralsCardinalV1> for NoZeroRelativeProvider {
        fn load(&self, req: DataRequest) -> Result<DataResponse<PluralsCardinalV1>, DataError> {
            icu_plurals::provider::Baked.load(req)
        }
    }

    impl DataProvider<DecimalSymbolsV1> for NoZeroRelativeProvider {
        fn load(&self, req: DataRequest) -> Result<DataResponse<DecimalSymbolsV1>, DataError> {
            icu_decimal::provider::Baked.load(req)
        }
    }

    impl DataProvider<DecimalDigitsV1> for NoZeroRelativeProvider {
        fn load(&self, req: DataRequest) -> Result<DataResponse<DecimalDigitsV1>, DataError> {
            icu_decimal::provider::Baked.load(req)
        }
    }

    impl DataProvider<RelativetimeDayLongV1> for NoZeroRelativeProvider {
        fn load(&self, req: DataRequest) -> Result<DataResponse<RelativetimeDayLongV1>, DataError> {
            let mut resp: DataResponse<RelativetimeDayLongV1> =
                icu_experimental::provider::Baked.load(req)?;
            // Keep -1 ("yesterday") and 1 ("tomorrow"), but omit the 0 entry.
            resp.payload.with_mut(|data| {
                data.zero_index = 1;
                data.relatives = VarZeroVec::from(&["yesterday", "", "tomorrow"]);
            });
            Ok(resp)
        }
    }

    // `en` is omitted from baked `RelativetimeDayLongV1` data so `Long` returns
    // `IdentifierNotFound` and this `Short` impl is exercised; keeping both guards
    // against future data changes.
    impl DataProvider<RelativetimeDayShortV1> for NoZeroRelativeProvider {
        fn load(
            &self,
            req: DataRequest,
        ) -> Result<DataResponse<RelativetimeDayShortV1>, DataError> {
            let mut resp: DataResponse<RelativetimeDayShortV1> =
                icu_experimental::provider::Baked.load(req)?;
            // Keep -1 ("yesterday") and 1 ("tomorrow"), but omit the 0 entry.
            resp.payload.with_mut(|data| {
                data.zero_index = 1;
                data.relatives = VarZeroVec::from(&["yesterday", "", "tomorrow"]);
            });
            Ok(resp)
        }
    }

    // Case 2: -0 with Numeric::Auto when no <relative type="0"> entry exists
    // falls through to the past pattern ("0 days ago"), while +0 uses future ("in 0 days").
    let mut options = RelativeTimeFormatterOptions::default();
    options.numeric = Some(Numeric::Auto);
    let formatter = RelativeTimeFormatter::try_new_long_day_unstable(
        &NoZeroRelativeProvider,
        locale!("en").into(),
        options,
    )
    .unwrap();

    let zero = 0.into();
    let neg_zero: Decimal = "-0".parse().unwrap();
    let minus_one = (-1).into();
    let one = 1.into();
    assert_writeable_eq!(formatter.format(&zero), "in 0 days");
    assert_writeable_eq!(formatter.format(&neg_zero), "0 days ago");
    assert_writeable_eq!(formatter.format(&minus_one), "yesterday");
    assert_writeable_eq!(formatter.format(&one), "tomorrow");
}

#[test]
fn test_short_width_fallback() {
    let mut auto = RelativeTimeFormatterOptions::default();
    auto.numeric = Some(Numeric::Auto);
    let mut always = RelativeTimeFormatterOptions::default();
    always.numeric = Some(Numeric::Always);
    let five: Decimal = 5.into();
    let minus_one: Decimal = (-1).into();
    let one: Decimal = 1.into();
    let two: Decimal = 2.into();

    // `en` long day matches short and is omitted from baked `Long` data, while narrow differs.
    let en_long = RelativeTimeFormatter::try_new_long_day(locale!("en").into(), auto).unwrap();
    let en_narrow = RelativeTimeFormatter::try_new_narrow_day(locale!("en").into(), auto).unwrap();
    assert_writeable_eq!(en_long.format(&five), "in 5 days");
    assert_writeable_eq!(en_long.format(&minus_one), "yesterday");
    assert_writeable_eq!(en_narrow.format(&five), "in 5d");
    assert_writeable_eq!(en_narrow.format(&minus_one), "yesterday");

    // `en-001` narrow day equals `en-001` short (`in 5 days`) while parent `en` narrow is `in 5d`.
    let en_001_narrow =
        RelativeTimeFormatter::try_new_narrow_day(locale!("en-001").into(), always).unwrap();
    assert_writeable_eq!(en_001_narrow.format(&five), "in 5 days");

    // `ar-EG` long/short/narrow year fall back consistently across widths and retain Arabic forms.
    let ar_long = RelativeTimeFormatter::try_new_long_year(locale!("ar-EG").into(), auto).unwrap();
    let ar_short =
        RelativeTimeFormatter::try_new_short_year(locale!("ar-EG").into(), auto).unwrap();
    let ar_narrow =
        RelativeTimeFormatter::try_new_narrow_year(locale!("ar-EG").into(), auto).unwrap();
    for v in [&one, &two, &five, &minus_one] {
        let short_out = writeable::Writeable::write_to_string(&ar_short.format(v)).into_owned();
        assert_writeable_eq!(ar_long.format(v), short_out);
        assert_writeable_eq!(ar_narrow.format(v), short_out);
    }

    // `und` omits all `Long` and `Narrow` entries and falls back to `Short`.
    let und_long = RelativeTimeFormatter::try_new_long_day(locale!("und").into(), always).unwrap();
    let und_short =
        RelativeTimeFormatter::try_new_short_day(locale!("und").into(), always).unwrap();
    let und_narrow =
        RelativeTimeFormatter::try_new_narrow_day(locale!("und").into(), always).unwrap();
    let und_short_out =
        writeable::Writeable::write_to_string(&und_short.format(&five)).into_owned();
    assert_writeable_eq!(und_long.format(&five), und_short_out);
    assert_writeable_eq!(und_narrow.format(&five), und_short_out);
}

#[test]
fn test_unstable_width_fallback() {
    use icu_decimal::provider::{DecimalDigitsV1, DecimalSymbolsV1};
    use icu_experimental::relativetime::provider::{RelativetimeDayLongV1, RelativetimeDayShortV1};
    use icu_plurals::provider::PluralsCardinalV1;
    use icu_provider::prelude::*;

    struct MissingLongProvider;

    impl DataProvider<PluralsCardinalV1> for MissingLongProvider {
        fn load(&self, req: DataRequest) -> Result<DataResponse<PluralsCardinalV1>, DataError> {
            icu_plurals::provider::Baked.load(req)
        }
    }

    impl DataProvider<DecimalSymbolsV1> for MissingLongProvider {
        fn load(&self, req: DataRequest) -> Result<DataResponse<DecimalSymbolsV1>, DataError> {
            icu_decimal::provider::Baked.load(req)
        }
    }

    impl DataProvider<DecimalDigitsV1> for MissingLongProvider {
        fn load(&self, req: DataRequest) -> Result<DataResponse<DecimalDigitsV1>, DataError> {
            icu_decimal::provider::Baked.load(req)
        }
    }

    impl DataProvider<RelativetimeDayLongV1> for MissingLongProvider {
        fn load(&self, req: DataRequest) -> Result<DataResponse<RelativetimeDayLongV1>, DataError> {
            Err(DataErrorKind::IdentifierNotFound.with_req(RelativetimeDayLongV1::INFO, req))
        }
    }

    impl DataProvider<RelativetimeDayShortV1> for MissingLongProvider {
        fn load(
            &self,
            req: DataRequest,
        ) -> Result<DataResponse<RelativetimeDayShortV1>, DataError> {
            icu_experimental::provider::Baked.load(req)
        }
    }

    let formatter = RelativeTimeFormatter::try_new_long_day_unstable(
        &MissingLongProvider,
        locale!("en").into(),
        RelativeTimeFormatterOptions::default(),
    )
    .unwrap();
    let five: Decimal = 5.into();
    assert_writeable_eq!(formatter.format(&five), "in 5 days");
}
