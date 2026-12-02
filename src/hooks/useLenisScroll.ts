// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

import Lenis from "lenis";
import { useEffect, useRef } from "react";

/**
 * Integrates smooth inertial scrolling into an overflow container.
 * Uses a single requestAnimationFrame loop, respects `prefers-reduced-motion`,
 * and tears down cleanly on unmount.
 */
export function useLenisScroll<T extends HTMLElement, C extends HTMLElement = HTMLDivElement>() {
  const wrapperRef = useRef<T | null>(null);
  const contentRef = useRef<C | null>(null);
  const lenisRef = useRef<Lenis | null>(null);

  useEffect(() => {
    const wrapper = wrapperRef.current;
    const content = contentRef.current;
    if (!wrapper || !content) return;

    const lenis = new Lenis({
      wrapper,
      content,
      lerp: 0.16,
      smoothWheel: true,
      wheelMultiplier: 0.95,
      autoRaf: false,
      respectReducedMotion: true,
    });

    lenisRef.current = lenis;
    let rafId = 0;

    const raf = (time: number) => {
      lenis.raf(time);
      rafId = requestAnimationFrame(raf);
    };
    rafId = requestAnimationFrame(raf);

    return () => {
      cancelAnimationFrame(rafId);
      lenis.destroy();
      lenisRef.current = null;
    };
  }, []);

  return { wrapperRef, contentRef, lenisRef };
}
