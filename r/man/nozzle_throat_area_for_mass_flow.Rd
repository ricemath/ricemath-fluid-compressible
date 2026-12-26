% Made by r/tools/generate.py. Do not edit.
\name{nozzle_throat_area_for_mass_flow}
\alias{nozzle_throat_area_for_mass_flow}
\alias{nozzle_throat_area_for_mass_flow_f32}
\title{nozzle throat area for mass flow}
\description{Tells you the throat area that passes a given mass flow when the flow is choked.}
\usage{
nozzle_throat_area_for_mass_flow(mdot, p0, t0, k, r)
nozzle_throat_area_for_mass_flow_f32(mdot, p0, t0, k, r)
}
\arguments{
\item{mdot}{The mass flow. (kg/s)}
\item{p0}{The stagnation pressure. (pascal)}
\item{t0}{The stagnation temperature. (kelvin)}
\item{k}{The ratio of specific heats. (no unit)}
\item{r}{The gas constant of the gas. (J/(kg K))}
}
\value{One number: the throat area in square metres.}
