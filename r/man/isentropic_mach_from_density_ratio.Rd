% Made by r/tools/generate.py. Do not edit.
\name{isentropic_mach_from_density_ratio}
\alias{isentropic_mach_from_density_ratio}
\alias{isentropic_mach_from_density_ratio_f32}
\title{isentropic mach from density ratio}
\description{Tells you the Mach number when you know the ratio of tank density to local density.}
\usage{
isentropic_mach_from_density_ratio(gamma, ratio)
isentropic_mach_from_density_ratio_f32(gamma, ratio)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{ratio}{(no unit): rho0/rho, the stagnation density over the local density. It is finite and at least 1.}
}
\value{The Mach number (no unit), at least 0.}
