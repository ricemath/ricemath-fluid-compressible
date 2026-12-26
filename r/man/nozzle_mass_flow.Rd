% Made by r/tools/generate.py. Do not edit.
\name{nozzle_mass_flow}
\alias{nozzle_mass_flow}
\alias{nozzle_mass_flow_f32}
\title{nozzle mass flow}
\description{Tells you the mass flow of gas through a nozzle section of known area and Mach number.}
\usage{
nozzle_mass_flow(area, mach, p0, t0, k, r)
nozzle_mass_flow_f32(area, mach, p0, t0, k, r)
}
\arguments{
\item{area}{The flow area. (square metre)}
\item{mach}{The Mach number at that area. (no unit)}
\item{p0}{The stagnation pressure. (pascal)}
\item{t0}{The stagnation temperature. (kelvin)}
\item{k}{The ratio of specific heats. (no unit)}
\item{r}{The gas constant of the gas. (J/(kg K))}
}
\value{One number: the mass flow in kg/s.}
