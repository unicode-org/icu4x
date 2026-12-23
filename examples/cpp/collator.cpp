// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#include <icu4x/Collator.hpp>
#include <icu4x/Locale.hpp>
#include <icu4x/Logger.hpp>

#include <array>
#include <cstdint>
#include <iostream>
#include <string_view>

using namespace icu4x;

int main() {
  Logger::init_simple_logger();

  // test 01 - basic collation example, default CollatorOptions

  std::string_view manna{ "manna" };
  std::string_view manana{ "mañana" };

  std::unique_ptr<Locale> locale = Locale::from_string("en").ok().value();
  CollatorOptionsV1 options = CollatorOptionsV1();
  auto foo = CollatorStrength();
  std::unique_ptr<Collator> collator = Collator::create_v1(*locale.get(), options).ok().value();
  auto actual = collator->compare(manna, manana);

  if (actual != 1) {
    std::cout << "Expected manna > mañana for locale " << locale->to_string() << std::endl;
    return 1;
  }

  locale = Locale::from_string("es").ok().value();
  collator = Collator::create_v1(*locale.get(), options).ok().value();
  actual = collator->compare(manna, manana);

  if (actual != -1) {
    std::cout << "Expected manna < mañana for locale " << locale->to_string() << std::endl;
    return 1;
  }

  // test 02 - collation strength example, requires non-default CollatorOptions

  std::string_view as{ "as" };
  std::string_view graveAs{ "às" };

  locale = Locale::from_string("en").ok().value();
  options.strength = CollatorStrength::Primary;
  collator = Collator::create_v1(*locale.get(), options).ok().value();
  actual = collator->compare(as, graveAs);

  if (actual != 0) {
    std::cout << "Expected as = às for primary strength, locale " << locale->to_string() << std::endl;
    return 1;
  }

  options.strength = CollatorStrength::Secondary;
  collator = Collator::create_v1(*locale.get(), options).ok().value();
  actual = collator->compare(as, graveAs);

  if (actual != -1) {
    std::cout << "Expected as < às for secondary strength, locale " << locale->to_string() << std::endl;
    return 1;
  }

  // test 03 - Latin-1 comparison (ASCII and non-ASCII)

  std::array<uint8_t, 5> alpha_latin1{ 'a', 'l', 'p', 'h', 'a' };
  std::array<uint8_t, 4> beta_latin1{ 'b', 'e', 't', 'a' };
  std::array<uint8_t, 5> manna_latin1{ 'm', 'a', 'n', 'n', 'a' };
  // "mañana" in ISO-8859-1 (ñ = 0xF1)
  std::array<uint8_t, 6> manana_latin1{ 'm', 'a', 0xF1, 'a', 'n', 'a' };
  std::array<uint8_t, 2> as_latin1{ 'a', 's' };
  // "às" in ISO-8859-1 (à = 0xE0)
  std::array<uint8_t, 2> grave_as_latin1{ 0xE0, 's' };
  std::array<uint8_t, 2> ax_latin1{ 'a', 'x' };
  // "aä" in ISO-8859-1 (ä = 0xE4)
  std::array<uint8_t, 2> a_diaeresis_latin1{ 'a', 0xE4 };

  options = CollatorOptionsV1();
  locale = Locale::from_string("en").ok().value();
  collator = Collator::create_v1(*locale.get(), options).ok().value();

  if (collator->compare_latin1(alpha_latin1, beta_latin1) != -1) {
    std::cout << "Expected alpha < beta in Latin-1" << std::endl;
    return 1;
  }
  if (collator->compare_latin1(alpha_latin1, alpha_latin1) != 0) {
    std::cout << "Expected alpha == alpha in Latin-1" << std::endl;
    return 1;
  }
  if (collator->compare_latin1(manna_latin1, manana_latin1) != 1) {
    std::cout << "Expected manna > mañana in Latin-1 for en" << std::endl;
    return 1;
  }

  locale = Locale::from_string("es").ok().value();
  collator = Collator::create_v1(*locale.get(), options).ok().value();
  if (collator->compare_latin1(manna_latin1, manana_latin1) != -1) {
    std::cout << "Expected manna < mañana in Latin-1 for es" << std::endl;
    return 1;
  }

  locale = Locale::from_string("en").ok().value();
  options.strength = CollatorStrength::Primary;
  collator = Collator::create_v1(*locale.get(), options).ok().value();
  if (collator->compare_latin1(as_latin1, grave_as_latin1) != 0) {
    std::cout << "Expected as == às in Latin-1 for primary strength" << std::endl;
    return 1;
  }
  if (collator->compare_latin1(ax_latin1, a_diaeresis_latin1) != 1) {
    std::cout << "Expected ax > aä in Latin-1 for en" << std::endl;
    return 1;
  }

  options.strength = CollatorStrength::Secondary;
  collator = Collator::create_v1(*locale.get(), options).ok().value();
  if (collator->compare_latin1(as_latin1, grave_as_latin1) != -1) {
    std::cout << "Expected as < às in Latin-1 for secondary strength" << std::endl;
    return 1;
  }

  locale = Locale::from_string("fi").ok().value();
  options.strength = CollatorStrength::Primary;
  collator = Collator::create_v1(*locale.get(), options).ok().value();
  if (collator->compare_latin1(ax_latin1, a_diaeresis_latin1) != -1) {
    std::cout << "Expected ax < aä in Latin-1 for fi" << std::endl;
    return 1;
  }

  // test 04 - mixed Latin-1 / UTF-16 comparison

  std::u16string_view alpha_utf16{ u"alpha" };
  std::u16string_view beta_utf16{ u"beta" };
  std::u16string_view manna_utf16{ u"manna" };
  std::u16string_view a_diaeresis_decomposed_utf16{ u"aa\u0308" };
  std::u16string_view a_macron_utf16{ u"a\u0101" };
  std::u16string_view a_caron_c_utf16{ u"a\u010D" };

  options = CollatorOptionsV1();
  locale = Locale::from_string("en").ok().value();
  collator = Collator::create_v1(*locale.get(), options).ok().value();

  if (collator->compare_latin1_utf16(alpha_latin1, beta_utf16) != -1) {
    std::cout << "Expected alpha (Latin-1) < beta (UTF-16)" << std::endl;
    return 1;
  }
  if (collator->compare_latin1_utf16(alpha_latin1, alpha_utf16) != 0) {
    std::cout << "Expected alpha (Latin-1) == alpha (UTF-16)" << std::endl;
    return 1;
  }
  if (collator->compare_latin1_utf16(beta_latin1, alpha_utf16) != 1) {
    std::cout << "Expected beta (Latin-1) > alpha (UTF-16)" << std::endl;
    return 1;
  }
  if (collator->compare_latin1_utf16(manana_latin1, manna_utf16) != -1) {
    std::cout << "Expected mañana (Latin-1) < manna (UTF-16) for en" << std::endl;
    return 1;
  }
  if (collator->compare_latin1_utf16(a_diaeresis_latin1, a_diaeresis_decomposed_utf16) != 0) {
    std::cout << "Expected aä (Latin-1) == aa\\u0308 (UTF-16)" << std::endl;
    return 1;
  }
  if (collator->compare_latin1_utf16(a_diaeresis_latin1, a_macron_utf16) != -1) {
    std::cout << "Expected aä (Latin-1) < aā (UTF-16) for en" << std::endl;
    return 1;
  }
  if (collator->compare_latin1_utf16(a_diaeresis_latin1, a_caron_c_utf16) != -1) {
    std::cout << "Expected aä (Latin-1) < ač (UTF-16) for en" << std::endl;
    return 1;
  }

  locale = Locale::from_string("es").ok().value();
  collator = Collator::create_v1(*locale.get(), options).ok().value();
  if (collator->compare_latin1_utf16(manana_latin1, manna_utf16) != 1) {
    std::cout << "Expected mañana (Latin-1) > manna (UTF-16) for es" << std::endl;
    return 1;
  }

  locale = Locale::from_string("fi").ok().value();
  options.strength = CollatorStrength::Primary;
  collator = Collator::create_v1(*locale.get(), options).ok().value();
  if (collator->compare_latin1_utf16(ax_latin1, u"a\u00E4") != -1) {
    std::cout << "Expected ax (Latin-1) < aä (UTF-16) for fi" << std::endl;
    return 1;
  }

  return 0;
}
