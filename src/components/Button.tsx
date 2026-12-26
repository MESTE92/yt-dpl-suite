import type { ButtonHTMLAttributes, ReactNode } from "react";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: "primary" | "secondary" | "subtle";
  size?: "medium" | "small";
  icon?: ReactNode;
  ref?: React.Ref<HTMLButtonElement>;
}

/** Knopf in drei Varianten: Hauptaktion, neutral und dezent. */
export function Button({
  variant = "secondary",
  size = "medium",
  icon,
  className = "",
  children,
  ...buttonProps
}: ButtonProps) {
  return (
    <button
      type="button"
      className={`button button--${variant} button--${size} ${className}`}
      {...buttonProps}
    >
      {icon}
      {children}
    </button>
  );
}
