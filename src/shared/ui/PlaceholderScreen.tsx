export function PlaceholderScreen({ screen }: { screen: string }) {
  return (
    <section className="panel placeholder-panel">
      <div>
        <p className="eyebrow">Next stage</p>
        <h3>{screen}</h3>
      </div>
    </section>
  );
}
