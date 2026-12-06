'use client';

import dynamic from 'next/dynamic';
import { usePathname } from 'next/navigation';
import { useEffect, useRef, useState } from 'react';

const RiveGeckoPopup = dynamic(() => import('./rive-gecko-popup'), { ssr: false });

function FooterAnimation() {
  const marker = useRef<HTMLDivElement>(null);
  const [visible, setVisible] = useState(false);

  useEffect(() => {
    const element = marker.current;
    if (!element || window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
      return;
    }
    const observer = new IntersectionObserver(([entry]) => {
      if (entry?.isIntersecting) {
        setVisible(true);
        observer.disconnect();
      }
    }, { rootMargin: '600px 0px' });
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  return <div ref={marker}>{visible ? <RiveGeckoPopup /> : null}</div>;
}

export default function LazyGeckoPopup() {
  return usePathname() === '/' ? <FooterAnimation /> : null;
}
