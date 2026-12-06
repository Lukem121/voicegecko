import type { ReactNode } from 'react';
import Footer from '../_landing/footer';
import Header from '../_landing/header';
import LazyGeckoPopup from '../_landing/lazy-gecko-popup';

export default function UnauthenticatedLayout({
  children,
}: {
  children: ReactNode;
}) {
  return (
    <div className="relative overflow-hidden">
      <Header />
      {children}
      <Footer />
      <LazyGeckoPopup />
    </div>
  );
}
