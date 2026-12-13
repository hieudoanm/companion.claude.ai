import type { Metadata } from 'next';
import { Inter } from 'next/font/google';
import type { FC, ReactNode } from 'react';
import Footer from '@/components/molecules/Footer';
import Navbar from '@/components/molecules/Navbar';
import './globals.css';

const THEME_INIT_SCRIPT = `(function(){try{var t=localStorage.getItem('claudeai-theme');if(!t){t='claudeai-light';}document.documentElement.setAttribute('data-theme',t);}catch(e){}})();`;

const inter = Inter({ subsets: ['latin'] });

const GITHUB = 'https://github.com/hieudoanm/companion.claude.ai';
const BASE =
  process.env.NODE_ENV === 'production' ? '/companion.claude.ai' : '';
// next/image with unoptimized does not apply basePath — mirror next.config.ts.
const LOGO =
  process.env.NODE_ENV === 'production'
    ? '/companion.claude.ai/logo.svg'
    : '/logo.svg';

const NAV_LINKS = [
  { label: 'Docs', href: '/docs/' },
  { label: 'Downloads', href: '/downloads/' },
];

const DESCRIPTION =
  'Claude Usage Widget — a free, open-source browser extension that shows your Claude plan usage (5-hour session and weekly windows) in a floating widget on claude.ai. Manifest V2 and V3 builds for Chromium and Firefox.';

export const metadata: Metadata = {
  metadataBase: new URL('https://hieudoanm.github.io/companion.claude.ai/'),
  title: {
    default: 'Claude Companion — Claude Usage Widget',
    template: '%s — Claude Companion',
  },
  description: DESCRIPTION,
  keywords: [
    'claude',
    'claude.ai',
    'claude usage',
    'claude plan limits',
    'claude code usage',
    'browser extension',
  ],
  authors: [{ name: 'Hieu Doan', url: 'https://hieudoanm.github.io' }],
  category: 'personal',
  openGraph: {
    siteName: 'Claude Companion',
    type: 'website',
    title: 'Claude Companion — Claude Usage Widget',
    description: DESCRIPTION,
    url: 'https://hieudoanm.github.io/companion.claude.ai/',
    images: ['/og.png'],
  },
  twitter: { card: 'summary_large_image', images: ['/og.png'] },
  icons: {
    icon: [
      { url: `${BASE}/favicon.ico`, sizes: 'any' },
      { url: `${BASE}/favicon.svg`, type: 'image/svg+xml' },
    ],
  },
};

const JSON_LD = {
  '@context': 'https://schema.org',
  '@graph': [
    {
      '@type': 'WebSite',
      name: 'Claude Companion',
      url: 'https://hieudoanm.github.io/companion.claude.ai/',
      description: DESCRIPTION,
    },
    {
      '@type': 'WebApplication',
      name: 'Claude Usage Widget',
      applicationCategory: 'BrowserApplication',
      operatingSystem: 'Chrome, Edge, Firefox',
      description:
        'Open-source browser extension that shows your Claude plan usage — 5-hour session and weekly windows — in a floating widget on claude.ai.',
      codeRepository: 'https://github.com/hieudoanm/companion.claude.ai',
      offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    },
  ],
};

interface RootLayoutProps {
  children: ReactNode;
}

const RootLayout: FC<RootLayoutProps> = ({ children }) => (
  <html
    lang="en"
    data-theme="claudeai-light"
    suppressHydrationWarning
    className={`scroll-smooth antialiased motion-reduce:scroll-auto ${inter.className}`}>
    <body className="bg-base-100 text-base-content m-0 leading-relaxed">
      <script dangerouslySetInnerHTML={{ __html: THEME_INIT_SCRIPT }} />
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(JSON_LD) }}
      />
      <Navbar
        name="Claude Companion"
        logoSrc={LOGO}
        links={NAV_LINKS}
        githubUrl={GITHUB}
      />
      {children}
      <Footer
        name="Claude Companion"
        tagline="Claude Usage Widget · MIT licensed"
        githubUrl={GITHUB}
      />
    </body>
  </html>
);

export default RootLayout;
