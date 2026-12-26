% Made by r/tools/generate.py. Do not edit.
\name{nozzle_discharge_mass_flow}
\alias{nozzle_discharge_mass_flow}
\alias{nozzle_discharge_mass_flow_f32}
\title{nozzle discharge mass flow}
\description{Tells you the mass flow of a nozzle for a given back pressure, with a discharge coefficient, and says if it is choked.}
\usage{
nozzle_discharge_mass_flow(area, p0, t0, back_pressure, k, r, discharge_coefficient)
nozzle_discharge_mass_flow_f32(area, p0, t0, back_pressure, k, r, discharge_coefficient)
}
\arguments{
\item{area}{The throat area. (square metre)}
\item{p0}{The stagnation pressure. (pascal)}
\item{t0}{The stagnation temperature. (kelvin)}
\item{back_pressure}{The pressure after the nozzle. (pascal)}
\item{k}{The ratio of specific heats. (no unit)}
\item{r}{The gas constant of the gas. (J/(kg K))}
\item{discharge_coefficient}{The discharge coefficient. (no unit)}
}
\value{A list of 2 numbers: the mass flow in kg/s and the choked flag (1 or 0).}
