// Texts that are still in English inside a right-to-left page (Arabic, Hebrew): the texts of the
// databases not translated yet (ClinPGx, CPIC, DPWG, FDA, MedlinePlus…). Read as right-to-left, a
// sentence shows its final full stop at the start («.genetic factors may…»). Every paragraph or list
// item with Latin letters and no right-to-left letter is marked `dir="ltr"`; the interface texts,
// which always carry Arabic or Hebrew letters, are left as they are (found by the author, 17-dic).
const RTL = /[֐-ࣿיִ-﷿ﹰ-﻿]/;
const LATIN = /[A-Za-zÀ-ɏ]/;
const BLOCKS = "p, li";

function mark(el: Element) {
  const text = el.textContent ?? "";
  if (!RTL.test(text) && LATIN.test(text)) {
    if (el.getAttribute("dir") !== "ltr") el.setAttribute("dir", "ltr");
  } else if (el.getAttribute("dir") === "ltr" && el.hasAttribute("data-bidi")) {
    el.removeAttribute("dir");
  }
  el.setAttribute("data-bidi", "");
}

function markAll(root: ParentNode) {
  root.querySelectorAll(BLOCKS).forEach(mark);
}

/// Starts marking the English blocks of `root` while the page is right-to-left; returns the
/// function that stops it and removes the marks.
export function watchLtrBlocks(root: HTMLElement): () => void {
  markAll(root);
  let queued = false;
  const observer = new MutationObserver(() => {
    if (queued) return;
    queued = true;
    requestAnimationFrame(() => {
      queued = false;
      markAll(root);
    });
  });
  observer.observe(root, { subtree: true, childList: true, characterData: true });
  return () => {
    observer.disconnect();
    root.querySelectorAll("[data-bidi]").forEach((el) => {
      if (el.getAttribute("dir") === "ltr") el.removeAttribute("dir");
      el.removeAttribute("data-bidi");
    });
  };
}
