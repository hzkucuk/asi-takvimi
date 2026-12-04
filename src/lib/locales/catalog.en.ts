// English overlay for the Turkish vaccine catalogue. Local (Turkish) names stay first so that parents
// can match them with the paper vaccine card and with what the health worker says.
import type { CatalogTexts } from "./catalog.types";

const catalogEn: CatalogTexts = {
  vaccines: {
    HEPB: {
      ad: "Hepatit B (hepatitis B)",
      kisa_ad: "Hepatit B",
      tam_ad: "Hepatit B vaccine (Hepatit B Aşısı, Hep-B)",
      aciklama: "Protects against the hepatitis B virus, which affects the liver. One dose is given at birth; the later doses are given as part of the 6-in-1 combined vaccine (Altılı karma).",
    },
    BCG: {
      ad: "BCG (tuberculosis)",
      kisa_ad: "BCG",
      tam_ad: "BCG vaccine (tuberculosis vaccine)",
      aciklama: "Protects against the severe forms of tuberculosis (TB) that are seen especially in children.",
    },
    KPA: {
      ad: "Zatürre (pneumococcal vaccine)",
      kisa_ad: "KPA",
      tam_ad: "Conjugate pneumococcal vaccine (Konjuge Pnömokok Aşısı, KPA)",
      aciklama: "Protects against serious diseases caused by pneumococcus bacteria, such as pneumonia, meningitis and ear infections.",
    },
    ALTILI: {
      ad: "Altılı karma (6-in-1: DTaP-IPV-Hib-HepB)",
      kisa_ad: "Altılı karma",
      tam_ad: "DaBT-İPA-Hib-HepB six-in-one combined vaccine (diphtheria, acellular pertussis [whooping cough], tetanus, inactivated polio, Hib and hepatitis B)",
      aciklama: "One injection protects against diphtheria, whooping cough, tetanus, polio, Hib (a bacterium that causes meningitis and pneumonia) and hepatitis B.",
    },
    OPA: {
      ad: "OPA (oral polio drops)",
      kisa_ad: "OPA",
      tam_ad: "Oral polio vaccine (Oral Polio Aşısı, OPA)",
      aciklama: "Given as drops by mouth; protects against polio. The injected polio vaccine is already part of the 6-in-1 combined vaccine (Altılı karma).",
    },
    KKK: {
      ad: "KKK (MMR: measles, rubella, mumps)",
      kisa_ad: "KKK",
      tam_ad: "KKK vaccine (Kızamık, Kızamıkçık, Kabakulak; measles, rubella, mumps)",
      aciklama: "Protects against measles, rubella and mumps with a single vaccine.",
    },
    SUCICEGI: {
      ad: "Su çiçeği (chickenpox)",
      kisa_ad: "Su çiçeği",
      tam_ad: "Chickenpox (varicella) vaccine (Suçiçeği Aşısı)",
      aciklama: "Protects against chickenpox.",
    },
    HEPA: {
      ad: "Hepatit A (hepatitis A)",
      kisa_ad: "Hepatit A",
      tam_ad: "Hepatitis A vaccine (Hepatit A Aşısı, Hep-A)",
      aciklama: "Protects against hepatitis A, a liver infection (jaundice) that spreads through dirty water and food.",
    },
    DABTIPA: {
      ad: "DaBT-İPA (4-in-1 booster: DTaP-IPV)",
      kisa_ad: "DaBT-İPA",
      tam_ad: "DaBT-İPA booster (diphtheria, acellular pertussis, tetanus, inactivated polio)",
      aciklama: "A booster dose before school that renews protection against diphtheria, whooping cough, tetanus and polio.",
    },
    TD: {
      ad: "Td (tetanus-diphtheria)",
      kisa_ad: "Td",
      tam_ad: "Td booster (adult-type tetanus-diphtheria vaccine)",
      aciklama: "Protection against tetanus and diphtheria is renewed during adolescence.",
    },
  },
  suggestions: {
    "HPV (Human Papilloma Virüsü)": {
      ad: "HPV (human papillomavirus)",
      not: "Not in the national schedule (2026); can be given privately. Your family doctor or paediatrician decides the right age and number of doses.",
    },
    "Rotavirüs": {
      ad: "Rotavirus (Rotavirüs)",
      not: "Not in the national schedule; can be given privately. Protects against rotavirus, which causes severe diarrhoea in babies. Your doctor decides the timing and doses.",
    },
    "Meningokok (ACWY ve B)": {
      ad: "Meningococcal (Meningokok: ACWY and B)",
      not: "Not in the national schedule; can be given privately. May be needed in some risk situations and for travel such as Hajj or Umrah. Ask your doctor.",
    },
    "Grip (influenza)": {
      ad: "Flu (Grip, influenza)",
      not: "Not in the national schedule for children. Ask your family doctor whether it is right for your child.",
    },
    "Herpes zoster, RSV vb.": {
      ad: "Herpes zoster (shingles), RSV, etc.",
      not: "Not in the national childhood schedule. Ask your doctor.",
    },
  },
  sources: {
    "2026-09": "National Childhood Immunization Schedule (Ulusal Çocukluk Dönemi Aşılama Takvimi), version updated as of 1 September 2026 (HSGM vaccine card 2026)",
  },
};

export default catalogEn;
