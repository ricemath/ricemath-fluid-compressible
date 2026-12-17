% Made by r/tools/generate.py. Do not edit.
\name{isentropic_density_ratio}
\alias{isentropic_density_ratio}
\alias{isentropic_density_ratio_f32}
\title{isentropic density ratio}
\description{Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.}
\usage{
isentropic_density_ratio(gamma, mach)
isentropic_density_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 0.}
}
\value{The ratio rho0/rho, the stagnation density over the local density (no unit).}
