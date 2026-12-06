import localFont from 'next/font/local';

export const plusJakartaSans = localFont({
  src: './PlusJakartaSans/plus-jakarta-sans-latin.woff2',
  variable: '--font-plus-jakarta-sans',
  weight: '200 800',
});

export const roobert = localFont({
  src: [
    {
      path: '../fonts/Roobert/roobert-regular.woff2',
      weight: '400',
      style: 'normal',
    },
    {
      path: '../fonts/Roobert/roobert-medium.woff2',
      weight: '500',
      style: 'normal',
    },
    {
      path: '../fonts/Roobert/roobert-semibold.woff2',
      weight: '600',
      style: 'normal',
    },
  ],
  variable: '--font-sans',
});
