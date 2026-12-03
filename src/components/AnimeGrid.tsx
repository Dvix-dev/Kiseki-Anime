import { Icon } from "./Icon";

/** Anime listo para pintarse como portada. */
export interface AnimePoster {
  id: number;
  title: string;
  coverUrl: string | null;
  subtitle: string;
}

interface AnimeGridProps {
  items: ReadonlyArray<AnimePoster>;
  onSelect?: (animeId: number) => void;
}

/** Rejilla de portadas con degradado y acción al pasar el ratón. */
export function AnimeGrid({ items, onSelect }: AnimeGridProps) {
  return (
    <ul className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4 2xl:grid-cols-5">
      {items.map((item) => (
        <li key={item.id}>
          <button
            type="button"
            className="group block w-full text-left"
            onClick={() => onSelect?.(item.id)}
          >
            <div className="relative overflow-hidden rounded-xl border border-oled-border/80 bg-oled-raised">
              {item.coverUrl ? (
                <img
                  src={item.coverUrl}
                  alt={`Portada de ${item.title}`}
                  loading="lazy"
                  className="aspect-[2/3] w-full object-cover transition-transform duration-500 group-hover:scale-105"
                />
              ) : (
                <div className="flex aspect-[2/3] w-full items-center justify-center text-xs text-slate-600">
                  Sin portada
                </div>
              )}

              <div className="absolute inset-0 bg-gradient-to-t from-black via-black/30 to-transparent opacity-85 transition-opacity group-hover:opacity-95" />

              <span className="absolute right-2 top-2 flex h-8 w-8 items-center justify-center rounded-full bg-black/70 text-white opacity-0 transition-opacity duration-200 group-hover:opacity-100">
                <Icon name="play" className="h-3.5 w-3.5" />
              </span>

              <div className="absolute inset-x-0 bottom-0 space-y-1 p-3">
                <p className="line-clamp-2 text-sm font-medium leading-snug text-white">
                  {item.title}
                </p>
                <p className="text-[11px] text-slate-300">{item.subtitle}</p>
              </div>
            </div>
          </button>
        </li>
      ))}
    </ul>
  );
}
