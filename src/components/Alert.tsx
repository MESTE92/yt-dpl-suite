interface AlertProps {
  title: string;
  body: string;
}

/** Fehlermeldung: was passiert ist und was hilft. */
export function Alert({ title, body }: AlertProps) {
  return (
    <div className="alert">
      <span aria-hidden="true" className="alert__mark">
        !
      </span>
      <div>
        <div className="alert__title">{title}</div>
        <div className="alert__body">{body}</div>
      </div>
    </div>
  );
}
