// URL configuration constants
export const APP_ROUTES = {
  HOME: '/',
  MARKETING: {
    PRICING: '/pricing',
    DOWNLOAD: '/download',
    DOWNLOAD_SUCCESS: '/download/success',
    CONTACT: '/contact',
    CONTACT_SUCCESS: '/contact/success',
    BLOG: '/blog',
  },

  LEGAL: {
    TERMS: '/terms/terms-of-service',
    PRIVACY: '/terms/privacy-policy',
    SECURITY_POLICY: '/terms/security-policy',
  },
  SOCIALS: {
    DISCORD: 'https://discord.gg/wfMY47mUvM',
    TWITTER: 'https://twitter.com/VoiceGeckoAI',
    GITHUB: 'https://github.com/Lukem121/voicegecko',
  },
} as const;
