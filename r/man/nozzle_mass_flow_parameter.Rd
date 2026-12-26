% Made by r/tools/generate.py. Do not edit.
\name{nozzle_mass_flow_parameter}
\alias{nozzle_mass_flow_parameter}
\alias{nozzle_mass_flow_parameter_f32}
\title{nozzle mass flow parameter}
\description{Gives the flow per unit area, scaled by the stagnation state, at one Mach number in a nozzle.}
\usage{
nozzle_mass_flow_parameter(mach, k)
nozzle_mass_flow_parameter_f32(mach, k)
}
\arguments{
\item{mach}{The Mach number. (no unit)}
\item{k}{The ratio of specific heats. (no unit)}
}
\value{One number: the mass flow parameter (no unit).}
