interface AnimePoster {
  id: number;
  title: string;
  coverUrl: string | null;
  subtitle: string;
}

interface AnimeGridProps {
  items: ReadonlyArray<AnimePoster>;
  onSelect?: (animeId: number) => void;
}

/** Rejilla de portadas con la ficha tipográfica bajo la imagen. */
export function AnimeGrid({ items, onSelect }: AnimeGridProps) {
  return (
    <ul className="grid grid-cols-2 gap-x-4 gap-y-7 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5">
      {items.map((item) => (
        <li key={item.id}>
          <button
            type="button"
            className="group block w-full text-left"
            onClick={() => onSelect?.(item.id)}
          >
            <div className="relative overflow-hidden rounded-md bg-ink-900">
              {item.coverUrl ? (
                <img
                  src={item.coverUrl}
                  alt={`Portada de ${item.title}`}
                  loading="lazy"
                  className="aspect-[2/3] w-full object-cover transition-opacity duration-300 group-hover:opacity-85"
                />
              ) : (
                <div className="flex aspect-[2/3] w-full items-center justify-center px-3 text-center text-[11px] text-slate-600">
                  Sin portada
                </div>
              )}
            </div>

            <p className="mt-2 line-clamp-2 text-[13px] font-medium leading-snug text-paper transition-colors duration-150 group-hover:text-accent">
              {item.title}
            </p>
            <p className="mt-0.5 text-[12px] text-slate-500">{item.subtitle}</p>
          </button>
        </li>
      ))}
    </ul>
  );
}
