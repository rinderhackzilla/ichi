import { createContext, useContext, useEffect, type ReactNode } from 'react';

export const languages = { de: 'Deutsch', en: 'English' } as const;
export type Language = keyof typeof languages;

const LanguageContext = createContext<Language>('de');

export function LanguageProvider({ language, children }: { language: Language; children: ReactNode }) {
  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);
  return <LanguageContext.Provider value={language}>{children}</LanguageContext.Provider>;
}

export const useLanguage = () => useContext(LanguageContext);

const translate = {
  de: (de: string, _en?: string) => de,
  en: (de: string, en?: string) => en ?? de,
} satisfies Record<Language, (de: string, en?: string) => string>;

export const useTranslation = () => translate[useLanguage()];
