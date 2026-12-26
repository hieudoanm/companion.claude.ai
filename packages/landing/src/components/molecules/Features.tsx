import type { FC } from 'react';
import type { IconType } from 'react-icons';
import Reveal from './Reveal';

export interface Feature {
  title: string;
  body: string;
  icon: IconType;
}

interface FeaturesProps {
  title: string;
  description: string;
  features: Feature[];
}

const Features: FC<FeaturesProps> = ({ title, description, features }) => (
  <section id="features" className="py-20">
    <div className="mx-auto w-full max-w-6xl px-5">
      <Reveal className="mx-auto mb-12 max-w-2xl text-center" duration={0.45}>
        <h2 className="text-base-content m-0 text-3xl leading-tight font-bold tracking-normal text-balance">
          {title}
        </h2>
        <p className="text-base-content/60 mt-3 text-lg">{description}</p>
      </Reveal>
      <div className="grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-3">
        {features.map((f, index) => (
          <Reveal key={f.title} duration={0.45} delay={index * 0.08}>
            <article className="card border-base-300 bg-base-100 h-full border p-6">
              <div className="bg-primary/10 text-primary mb-3.5 flex h-11 w-11 items-center justify-center rounded-lg">
                <f.icon className="h-6 w-6" />
              </div>
              <h3 className="text-base-content m-0 mb-2 text-lg leading-tight text-balance">
                {f.title}
              </h3>
              <p className="text-base-content/60 text-sm">{f.body}</p>
            </article>
          </Reveal>
        ))}
      </div>
    </div>
  </section>
);

export default Features;
