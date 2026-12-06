/** @type {import('next').NextConfig} */
const config = {
  output: 'export',
  transpilePackages: ['@acme/ui'],
  images: { unoptimized: true },
};

export default config;
