import type { ReactNode } from "react";
import visualManual from "./visualmanual.json";

export default function EjecucionesLayout({ children }: { children: ReactNode }) {
  const assets = `/visualmanual/${visualManual.version}`;
  return (
    <>
      <link rel="stylesheet" href={`${assets}/tokens.css`} precedence="visualmanual" />
      <link rel="stylesheet" href={`${assets}/components.css`} precedence="visualmanual" />
      {children}
    </>
  );
}
