% Made by r/tools/generate.py. Do not edit.
\name{nozzle_choked_mass_flow}
\alias{nozzle_choked_mass_flow}
\alias{nozzle_choked_mass_flow_f32}
\title{nozzle choked mass flow}
\description{Tells you the largest mass flow that a nozzle throat can pass, when the flow is choked.}
\usage{
nozzle_choked_mass_flow(throat_area, p0, t0, k, r)
nozzle_choked_mass_flow_f32(throat_area, p0, t0, k, r)
}
\arguments{
\item{throat_area}{The throat area. (square metre)}
\item{p0}{The stagnation pressure. (pascal)}
\item{t0}{The stagnation temperature. (kelvin)}
\item{k}{The ratio of specific heats. (no unit)}
\item{r}{The gas constant of the gas. (J/(kg K))}
}
\value{One number: the choked mass flow in kg/s.}
